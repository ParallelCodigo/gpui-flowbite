//! QR encoding and a video surface with optional local media decoding.
use crate::{Button, ButtonVariant, ControlSize, Icon, Range, Theme, Tone, controls::Handler};
use gpui::{
    AnyElement, App, Bounds, ElementId, Role, SharedString, Window, canvas, div, fill, point,
    prelude::*, px, rgb, size,
};
use std::{rc::Rc, time::Duration};

pub use qrcode::types::QrError;

/// A QR symbol with a four-module quiet zone. Clone and reuse the encoded value across frames.
#[derive(IntoElement, Clone)]
pub struct QrCode {
    id: ElementId,
    label: SharedString,
    data: Rc<qrcode::QrCode>,
    scale: u8,
}
impl QrCode {
    /// Encode bytes locally. The accessible label should describe the destination.
    ///
    /// # Errors
    /// Returns [`QrError`] if the data cannot fit in a QR symbol.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl AsRef<[u8]>,
    ) -> Result<Self, QrError> {
        Ok(Self {
            id: id.into(),
            label: label.into(),
            data: Rc::new(qrcode::QrCode::new(data)?),
            scale: 5,
        })
    }
    /// Set the side length of one module in logical pixels, from 1 to 32.
    pub fn module_size(mut self, pixels: u8) -> Self {
        self.scale = pixels.clamp(1, 32);
        self
    }
    /// The full edge length, including the white border, in logical pixels.
    pub fn pixels(&self) -> usize {
        (self.data.width() + 8) * usize::from(self.scale)
    }
}
impl RenderOnce for QrCode {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let side = self.pixels() as f32;
        let scale = f32::from(self.scale);
        let code = self.data;
        div()
            .id(self.id)
            .role(Role::Image)
            .aria_label(self.label)
            .flex_none()
            .size(px(side))
            .bg(rgb(0xffffff))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        // Paint horizontal runs in a single canvas, avoiding thousands of child elements.
                        for y in 0..code.width() {
                            let mut x = 0;
                            while x < code.width() {
                                if code[(x, y)] == qrcode::Color::Light {
                                    x += 1;
                                    continue;
                                }
                                let first = x;
                                while x < code.width() && code[(x, y)] == qrcode::Color::Dark {
                                    x += 1;
                                }
                                let start = b.origin
                                    + point(
                                        px((first + 4) as f32 * scale),
                                        px((y + 4) as f32 * scale),
                                    );
                                w.paint_quad(fill(
                                    Bounds::new(
                                        start,
                                        size(px((x - first) as f32 * scale), px(scale)),
                                    ),
                                    rgb(0x000000),
                                ));
                            }
                        }
                    },
                )
                .size_full(),
            )
    }
}

/// Transport requests from [`Video`]. Times are absolute offsets from the beginning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoAction {
    /// Start or resume playback.
    Play,
    /// Pause playback.
    Pause,
    /// Move playback to an absolute time.
    Seek(Duration),
    /// Set the audio mute state.
    Mute(bool),
}

/// Responsive video surface for a host-supplied frame and playback state.
/// Enable the `video` feature to use the built-in local player.
#[derive(IntoElement)]
pub struct Video {
    id: ElementId,
    label: SharedString,
    frame: AnyElement,
    position: Duration,
    duration: Duration,
    playing: bool,
    muted: bool,
    seekable: bool,
    height: f32,
    action: Option<Handler<VideoAction>>,
}
impl Video {
    /// Create a video surface around a GPUI image, poster or other frame element.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        frame: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            frame: frame.into_any_element(),
            position: Duration::ZERO,
            duration: Duration::ZERO,
            playing: false,
            muted: false,
            seekable: true,
            height: 300.,
            action: None,
        }
    }
    /// Provide the current position and duration. A zero duration disables seeking.
    pub fn timeline(mut self, position: Duration, duration: Duration) -> Self {
        self.position = position;
        self.duration = duration;
        self
    }
    /// Set the transport button to match the host's playing state.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }
    /// Set the current mute state.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }
    /// Disable the scrubber for live or non-seekable sources.
    pub fn seekable(mut self, seekable: bool) -> Self {
        self.seekable = seekable;
        self
    }
    /// Set the frame height in logical pixels.
    pub fn height(mut self, pixels: u16) -> Self {
        self.height = f32::from(pixels.max(48));
        self
    }
    /// Route transport controls to the host player.
    pub fn on_action(
        mut self,
        handler: impl Fn(&VideoAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Rc::new(handler));
        self
    }
}
fn timestamp(duration: Duration) -> String {
    let s = duration.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}
impl RenderOnce for Video {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let mut root = div()
            .id(self.id)
            .role(Role::Video)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(12.))
            .overflow_hidden()
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .child(
                div()
                    .bg(rgb(0x080c14))
                    .w_full()
                    .h(px(self.height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.frame),
            );
        if let Some(f) = self.action {
            let toggle = f.clone();
            let seek = f.clone();
            let (label, icon, action) = if self.playing {
                ("Pause", Icon::Pause, VideoAction::Pause)
            } else {
                ("Play", Icon::Play, VideoAction::Play)
            };
            let scrubber = Range::new(
                "timeline",
                crate::Locale::text(cx, "Playhead"),
                self.position.as_secs_f64(),
            )
            .limits(0., self.duration.as_secs_f64())
            .step(0.1)
            .disabled(!self.seekable || self.duration.is_zero())
            .on_change(move |value, w, cx| {
                let pos = Duration::try_from_secs_f64(*value).unwrap_or(self.duration);
                seek(&VideoAction::Seek(pos.min(self.duration)), w, cx);
            });
            root = root.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(8.))
                    .text_size(px(12.))
                    .child(
                        Button::icon_only("play", crate::Locale::text(cx, label), icon)
                            .pill()
                            .size(ControlSize::Small)
                            .on_click(move |_, w, cx| toggle(&action, w, cx)),
                    )
                    .child(timestamp(self.position))
                    .child(div().flex_1().min_w_0().child(scrubber))
                    .child(timestamp(self.duration))
                    .child(
                        Button::new(
                            "mute",
                            crate::Locale::text(cx, if self.muted { "Unmute" } else { "Mute" }),
                        )
                        .size(ControlSize::Small)
                        .tone(Tone::Neutral)
                        .variant(ButtonVariant::Ghost)
                        .on_click(move |_, w, cx| f(&VideoAction::Mute(!self.muted), w, cx)),
                    ),
            );
        }
        root
    }
}

/// File playback backed by Alhazen's decoding threads. Mount as a GPUI entity.
/// Decoder and output support vary with the platform and local FFmpeg installation.
#[cfg(feature = "video")]
pub struct VideoPlayer {
    player: alhazen_core::Player,
    label: SharedString,
    frame: Option<(Duration, std::sync::Arc<gpui::RenderImage>)>,
    awaiting_frame: bool,
    cleanup_registered: bool,
}

#[cfg(feature = "video")]
impl VideoPlayer {
    /// Open a local file paused. Do this outside the render loop, preferably on a background executor.
    ///
    /// # Errors
    /// Returns a media error when the file cannot be opened, demuxed or decoded.
    pub fn open(path: impl Into<std::path::PathBuf>) -> Result<Self, alhazen_core::Error> {
        use alhazen_core::{Player, PlayerConfig, Source};
        let path = path.into();
        let label = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
            .into();
        let config = PlayerConfig {
            max_output_size: Some((1920, 1080)),
            ..PlayerConfig::default()
        };
        let player = Player::open(Source::File(path), config)?;
        Ok(Self {
            player,
            label,
            frame: None,
            awaiting_frame: true,
            cleanup_registered: false,
        })
    }
    /// Operate the transport from a host shortcut or a [`Video`] listener.
    pub fn apply(&mut self, action: VideoAction, cx: &mut Context<Self>) {
        match action {
            VideoAction::Play => self.player.play(),
            VideoAction::Pause => self.player.pause(),
            VideoAction::Mute(muted) => self.player.set_muted(muted),
            VideoAction::Seek(position) => {
                if self.player.is_seekable() {
                    self.player.seek(position);
                    self.awaiting_frame = true;
                }
            }
        }
        cx.notify();
    }
}
#[cfg(feature = "video")]
impl Render for VideoPlayer {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use alhazen_core::{PlayerEvent, PlayerState, VideoFrame};
        use gpui::{ObjectFit, RenderImage, img};
        use std::sync::Arc;
        if !self.cleanup_registered {
            // The final frame has no successor to evict it from the window's atlas.
            cx.on_release_in(w, |this, w, _| {
                if let Some((_, image)) = this.frame.take() {
                    let _ = w.drop_image(image);
                }
            })
            .detach();
            self.cleanup_registered = true;
        }
        let state = self.player.state();
        let playing = matches!(state, PlayerState::Playing | PlayerState::Buffering);
        for event in self.player.events().try_iter() {
            if matches!(
                event,
                PlayerEvent::FrameReady | PlayerEvent::Ended | PlayerEvent::Error(_)
            ) {
                self.awaiting_frame = false;
            }
        }
        if let Some(VideoFrame::Bgra {
            width,
            height,
            bgra,
            pts,
        }) = self.player.current_frame()
            && self.frame.as_ref().map(|(old, _)| *old) != Some(pts)
            && let Some(pixels) = image::RgbaImage::from_raw(width, height, bgra.to_vec())
        {
            // RenderImage stores BGRA bytes in the image crate's four-channel container.
            // Retire old atlas entries rather than retaining one texture per video frame.
            let next = Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]));
            if let Some((_, old)) = self.frame.replace((pts, next)) {
                let _ = w.drop_image(old);
            }
            self.awaiting_frame = false;
        }
        if playing
            || matches!(state, PlayerState::Loading)
            || (self.awaiting_frame && self.player.has_video() && !state.is_error())
        {
            w.request_animation_frame();
        }
        let frame = match (&state, &self.frame) {
            (PlayerState::Error(err), _) => div()
                .p_4()
                .text_color(rgb(0xffffff))
                .child(err.to_string())
                .into_any_element(),
            (_, Some((_, frame))) => img(frame.clone())
                .object_fit(ObjectFit::Contain)
                .size_full()
                .into_any_element(),
            _ => div()
                .text_color(rgb(0xffffff))
                .child(self.label.clone())
                .into_any_element(),
        };
        Video::new("video", self.label.clone(), frame)
            .timeline(
                self.player.position(),
                self.player.duration().unwrap_or_default(),
            )
            .playing(playing)
            .muted(self.player.is_muted())
            .seekable(self.player.is_seekable())
            .on_action(cx.listener(|this, action: &VideoAction, _, cx| this.apply(*action, cx)))
    }
}

#[cfg(all(test, feature = "video"))]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use std::time::Instant;

    #[test]
    fn missing_media_returns_error() {
        assert!(VideoPlayer::open("missing-test-video.invalid").is_err());
    }

    // Decoding is asynchronous. Wait for a real decoded frame before testing the transport.
    #[gpui::test]
    #[ignore = "set GPUI_FLOWBITE_VIDEO_FIXTURE to a seekable video at least two seconds long"]
    fn local_playback(cx: &mut TestAppContext) {
        let path = std::env::var_os("GPUI_FLOWBITE_VIDEO_FIXTURE").unwrap();
        let player = VideoPlayer::open(path).unwrap();
        let (view, cx) = cx.add_window_view(move |_, _| player);
        view.update(cx, |v, cx| {
            v.apply(VideoAction::Mute(true), cx);
            assert!(v.player.is_muted());
            v.apply(VideoAction::Play, cx);
        });
        let start = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(40));
            view.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            if view.read_with(cx, |v, _| {
                v.frame
                    .as_ref()
                    .is_some_and(|(pts, _)| *pts > Duration::ZERO)
            }) {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(8),
                "no advancing video frame"
            );
        }
        view.update(cx, |v, cx| {
            v.apply(VideoAction::Pause, cx);
            v.apply(VideoAction::Seek(Duration::from_secs(1)), cx);
            assert!(
                v.player.position().abs_diff(Duration::from_secs(1)) < Duration::from_millis(100)
            );
        });
    }
}
