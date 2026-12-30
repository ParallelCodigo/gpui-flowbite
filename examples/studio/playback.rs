//! A silent slideshow drives the Video transport even in a default build.
//! With the optional decoder, local videos can replace it without blocking input.
use super::*;
#[cfg(feature = "video")]
use gpui_flowbite::{Button, FileInput, FileSelection, VideoPlayer};
use gpui_flowbite::{Video, VideoAction};
use std::time::Duration;

const LENGTH: Duration = Duration::from_secs(12);

#[derive(Default)]
pub(super) struct Player {
    position: Duration,
    playing: bool,
    muted: bool,
    generation: u64,
    #[cfg(feature = "video")]
    local: Option<gpui::Entity<VideoPlayer>>,
    #[cfg(feature = "video")]
    loading: bool,
    #[cfg(feature = "video")]
    caption: SharedString,
}

impl Player {
    pub fn pause(&mut self, _cx: &mut Context<Studio>) {
        self.playing = false;
        self.generation += 1;
        #[cfg(feature = "video")]
        if let Some(player) = &self.local {
            player.update(_cx, |p, cx| p.apply(VideoAction::Pause, cx));
        }
    }
}

impl Studio {
    pub(super) fn video(&self, t: Theme, cx: &Context<Self>) -> Div {
        let p = &self.player;
        let frame = (p.position.as_secs() / 4).min(2) as usize;
        let preview = Video::new("slideshow", "Alpine lake", self.demo.picture(frame, 210.))
            .height(210)
            .playing(p.playing)
            .muted(p.muted)
            .timeline(p.position, LENGTH)
            .seekable(true)
            .on_action(cx.listener(|v, a: &VideoAction, _, cx| v.transport(*a, cx)));
        let sample = stack()
            .child(preview)
            .child(muted(t).child("Alpine lake  ·  Silent slideshow  ·  12 seconds"));
        #[cfg(not(feature = "video"))]
        {
            sample.child(
                gpui_flowbite::Clipboard::new("playback", format!("{LAUNCH} --features video"))
                    .label("Copy local playback command"),
            )
        }
        #[cfg(feature = "video")]
        {
            let files = FileInput::new("choose-video", "Open video")
                .disabled(p.loading)
                .caption(p.caption.clone())
                .on_change(cx.listener(|v, files: &FileSelection, _, cx| match files {
                    FileSelection::Picked(paths) => {
                        if let Some(path) = paths.first() {
                            v.open_video(path.clone(), cx);
                        }
                    }
                    FileSelection::Error(e) => {
                        v.player.caption = e.clone().into();
                        cx.notify();
                    }
                    FileSelection::Cancelled => {}
                }));
            let body = if let Some(local) = &p.local {
                stack().child(local.clone()).child(
                    row().child(
                        Button::new("unload", "Back to slideshow")
                            .disabled(p.loading)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.player.pause(cx);
                                v.player.local = None;
                                v.player.caption = "".into();
                                cx.notify();
                            })),
                    ),
                )
            } else {
                sample
            };
            body.child(files)
        }
    }

    fn transport(&mut self, action: VideoAction, cx: &mut Context<Self>) {
        let p = &mut self.player;
        match action {
            VideoAction::Pause => p.pause(cx),
            VideoAction::Seek(to) => p.position = to.min(LENGTH),
            VideoAction::Mute(value) => p.muted = value,
            VideoAction::Play if p.playing => return,
            VideoAction::Play => {
                if p.position >= LENGTH {
                    p.position = Duration::ZERO;
                }
                p.playing = true;
                let generation = p.generation;
                let executor = cx.background_executor().clone();
                cx.spawn(async move |studio, cx| {
                    let mut last = std::time::Instant::now();
                    loop {
                        executor.timer(Duration::from_millis(100)).await;
                        let now = std::time::Instant::now();
                        // A newly started loop must never inherit a previous timer.
                        let keep = studio
                            .update(cx, |s, cx| {
                                let player = &mut s.player;
                                if !player.playing || generation != player.generation {
                                    return false;
                                }
                                player.position = (player.position + (now - last)).min(LENGTH);
                                player.playing = player.position < LENGTH;
                                cx.notify();
                                player.playing
                            })
                            .unwrap_or(false);
                        if !keep {
                            break;
                        }
                        last = now;
                    }
                })
                .detach();
            }
        }
        cx.notify();
    }

    #[cfg(feature = "video")]
    fn open_video(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        self.player.pause(cx);
        self.player.loading = true;
        self.player.caption = "Opening…".into();
        cx.notify();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let task = cx
            .background_executor()
            .spawn(async move { VideoPlayer::open(path) });
        cx.spawn(async move |studio, cx| {
            let result = task.await;
            let _ = studio.update(cx, |s, cx| {
                s.player.loading = false;
                s.player.pause(cx);
                match result {
                    Ok(player) => {
                        s.player.local = Some(cx.new(|_| player));
                        s.player.caption = name.into();
                    }
                    Err(e) => s.player.caption = e.to_string().into(),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
