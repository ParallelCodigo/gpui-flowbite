//! Application-wide metrics and language. Components can take a local copy of the metrics.
use crate::Theme;
use gpui::{App, Global, SharedString};
use std::collections::HashMap;

/// Layout and type tokens in logical pixels. Start with the defaults and change selected values.
/// A local palette here takes precedence over the color theme installed in the app.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    /// Optional color override for a particular control or family.
    pub palette: Option<Theme>,
    /// Default text size in logical pixels (10–20).
    pub font_size: u8,
    /// Optional system font family. None inherits the surrounding view's font.
    pub font_family: Option<&'static str>,
    /// Medium button height in logical pixels (32–64).
    pub height: u8,
    /// Corner radius for controls.
    pub radius: u8,
    /// Gap between related items, including icons and labels.
    pub gap: u8,
    /// Internal padding of a card.
    pub padding: u8,
    /// Use elevation on cards and filled actions.
    pub shadow: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            palette: None,
            font_size: 14,
            font_family: None,
            height: 40,
            radius: 8,
            gap: 8,
            padding: 20,
            shadow: false,
        }
    }
}
impl Global for Appearance {}
impl Appearance {
    /// A denser starting point for desktop tools.
    pub fn compact() -> Self {
        Self {
            height: 34,
            font_size: 13,
            gap: 5,
            radius: 5,
            padding: 12,
            ..Self::default()
        }
    }
    /// Read the defaults, without mutating them.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
    /// Replace the default metrics and redraw open windows.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
    pub(crate) fn theme(self, cx: &App) -> Theme {
        self.palette.unwrap_or_else(|| Theme::current(cx))
    }
    pub(crate) fn font(self) -> f32 {
        self.font_size.clamp(10, 20).into()
    }
    pub(crate) fn control(self) -> f32 {
        self.height.clamp(32, 64).into()
    }
}

/// Translations for built-in labels. Application-provided labels are always left untouched.
/// Install once at startup, or install a new value to change languages at runtime.
#[derive(Default, Clone)]
pub struct Locale {
    words: HashMap<&'static str, SharedString>,
    rtl: bool,
}
impl Global for Locale {}
impl Locale {
    /// Spanish translations for the common controls, calendars and desktop commands.
    pub fn spanish() -> Self {
        let mut locale = Self::default();
        for (en, es) in [
            ("Breadcrumb", "Ruta"),
            ("Pagination", "Paginación"),
            ("Page", "Página"),
            ("Previous page", "Página anterior"),
            ("Next page", "Página siguiente"),
            ("Slideshow", "Presentación"),
            ("Slide", "Diapositiva"),
            ("of", "de"),
            ("Show slide", "Mostrar diapositiva"),
            ("Play", "Reproducir"),
            ("Pause", "Pausar"),
            ("Mute", "Silenciar"),
            ("Unmute", "Activar audio"),
            ("Playhead", "Posición"),
            ("No file selected", "Ningún archivo seleccionado"),
            ("Dismiss alert", "Cerrar alerta"),
            ("Event", "Evento"),
            ("Close", "Cerrar"),
            ("Clear", "Limpiar"),
            ("Copy", "Copiar"),
            ("Loading", "Cargando"),
            ("Disabled", "Desactivado"),
            ("Search", "Buscar"),
            ("Clear search", "Borrar búsqueda"),
            ("Increase", "Aumentar"),
            ("Decrease", "Disminuir"),
            ("No results", "Sin resultados"),
            ("Previous month", "Mes anterior"),
            ("Next month", "Mes siguiente"),
            ("Unavailable", "No disponible"),
            ("January", "Enero"),
            ("February", "Febrero"),
            ("March", "Marzo"),
            ("April", "Abril"),
            ("May", "Mayo"),
            ("June", "Junio"),
            ("July", "Julio"),
            ("August", "Agosto"),
            ("September", "Septiembre"),
            ("October", "Octubre"),
            ("November", "Noviembre"),
            ("December", "Diciembre"),
            ("Mo", "Lu"),
            ("Tu", "Ma"),
            ("We", "Mi"),
            ("Th", "Ju"),
            ("Fr", "Vi"),
            ("Sa", "Sá"),
            ("Su", "Do"),
            ("Hour", "Hora"),
            ("Minute", "Minuto"),
            ("Time", "Hora"),
            ("Start", "Inicio"),
            ("End", "Fin"),
            ("Notifications", "Notificaciones"),
            ("No notifications", "Sin notificaciones"),
            ("Clear all", "Borrar todo"),
            ("Bold", "Negrita"),
            ("Italic", "Cursiva"),
            ("Underline", "Subrayado"),
            ("Commands", "Comandos"),
            ("Remove", "Quitar"),
            ("Resize", "Ajustar tamaño"),
            ("Previous", "Anterior"),
            ("Next", "Siguiente"),
            ("Code", "Código"),
            ("Dismiss", "Descartar"),
            ("Required", "Obligatorio"),
            ("Add", "Agregar"),
        ] {
            locale.words.insert(en, es.into());
        }
        locale
    }
    /// Replace a built-in English string or add a string for an app-specific control.
    pub fn with(mut self, key: &'static str, translation: impl Into<SharedString>) -> Self {
        self.words.insert(key, translation.into());
        self
    }
    /// Mirror directional groups and navigation. Text shaping stays with GPUI.
    pub fn right_to_left(mut self, enabled: bool) -> Self {
        self.rtl = enabled;
        self
    }
    /// Activate this language for all windows.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
    /// Whether directional layout should be mirrored.
    pub fn is_rtl(cx: &App) -> bool {
        cx.try_global::<Self>().is_some_and(|locale| locale.rtl)
    }
    /// Translate a label. Missing keys fall back to their original text.
    pub fn text(cx: &App, key: &str) -> SharedString {
        cx.try_global::<Self>()
            .and_then(|l| l.words.get(key))
            .cloned()
            .unwrap_or_else(|| key.to_owned().into())
    }
}
