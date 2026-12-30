//! Persist only display choices and favorite component names. Field contents,
//! chosen files and clipboard data never enter the preferences file.
use super::catalog::{ALL, Component as C};
use gpui::App;
use gpui_flowbite::{Appearance, Locale, Swatch, Theme};
use std::{collections::HashSet, env, fs, path::PathBuf};

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Preferences {
    pub dark: bool,
    pub accent: usize,
    pub compact: bool,
    pub spanish: bool,
    pub rtl: bool,
    pub favorites: HashSet<C>,
}

pub const ACCENTS: [u32; 5] = [0x5055e8, 0x1764de, 0x007963, 0x8a41d2, 0xc73966];

fn file() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        PathBuf::from(env::var_os("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(env::var_os("HOME")?).join("Library/Application Support")
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".config")))?
    };
    Some(base.join("gpui-flowbite-studio").join("preferences.txt"))
}

impl Preferences {
    pub fn load() -> Self {
        file()
            .and_then(|path| fs::read_to_string(path).ok())
            .map(|s| Self::decode(&s))
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(path) = file() {
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, self.encode())?;
        }
        Ok(())
    }

    fn encode(&self) -> String {
        let mut text = format!(
            "dark={}\naccent={}\ncompact={}\nspanish={}\nrtl={}\n",
            self.dark, self.accent, self.compact, self.spanish, self.rtl
        );
        for item in ALL {
            if self.favorites.contains(item) {
                text.push_str(&format!("favorite={}\n", item.name()));
            }
        }
        text
    }

    fn decode(text: &str) -> Self {
        let mut prefs = Self::default();
        for (key, v) in text.lines().filter_map(|s| s.split_once('=')) {
            match key {
                "dark" => prefs.dark = v == "true",
                "compact" => prefs.compact = v == "true",
                "spanish" => prefs.spanish = v == "true",
                "rtl" => prefs.rtl = v == "true",
                "accent" => {
                    prefs.accent = v.parse().ok().filter(|&i| i < ACCENTS.len()).unwrap_or(0)
                }
                "favorite" => {
                    if let Some(&item) = ALL.iter().find(|c| c.name() == v) {
                        prefs.favorites.insert(item);
                    }
                }
                _ => {}
            }
        }
        prefs
    }

    /// Keep the chrome and all native controls on one GPUI theme, including overlays.
    pub fn install(&self, cx: &mut App) {
        let mut t = if self.dark {
            Theme {
                canvas: 0x10121b,
                surface: 0x1b1e2b,
                raised: 0x252938,
                border: 0x303546,
                track: 0x485064,
                text: 0xf4f5fc,
                muted: 0xabb3c9,
                ..Theme::dark()
            }
        } else {
            Theme {
                canvas: 0xf6f7fb,
                surface: 0xffffff,
                raised: 0xf1f3f8,
                border: 0xe1e5ef,
                track: 0xc9d0df,
                text: 0x191e32,
                muted: 0x606b84,
                ..Theme::light()
            }
        };
        let indigo = if self.dark {
            Swatch::new(0x6567ef, 0x5152d6, 0x2c2e58, 0xbabaff, 0x47488f)
        } else {
            Swatch::new(ACCENTS[0], 0x3d42cf, 0xedeeff, 0x4749cd, 0xccccff)
        };
        let pink = if self.dark {
            Swatch::new(0xc73966, 0xac224e, 0x501c36, 0xffadcc, 0x9a3856)
        } else {
            Swatch::new(0xc73966, 0xac224e, 0xffe4ee, 0xb21d4c, 0xffbbd1)
        };
        if !self.dark {
            t.success = Swatch::new(0x008969, 0x00694e, 0xdff8ed, 0x047153, 0x9de6c7);
            t.warning = Swatch::new(0xca780b, 0x975003, 0xfff2d7, 0x9b5609, 0xffdc97);
            t.danger = Swatch::new(0xd63853, 0xb62642, 0xffe6eb, 0xb92340, 0xffb8c7);
            t.purple = Swatch::new(0x8a41d2, 0x7128b8, 0xf2e8ff, 0x7533ba, 0xe1ceff);
        }
        t.primary = [indigo, t.primary, t.success, t.purple, pink][self.accent];
        t.focus = t.primary.text;
        t.install(cx);
        (if self.compact {
            Appearance::compact()
        } else {
            Appearance::default()
        })
        .install(cx);
        (if self.spanish {
            Locale::spanish()
        } else {
            Locale::default()
        })
        .right_to_left(self.rtl)
        .install(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_ignore_unknown_entries() {
        let prefs = Preferences {
            dark: true,
            accent: 3,
            favorites: [C::Button, C::Toast].into(),
            ..Default::default()
        };
        assert_eq!(Preferences::decode(&prefs.encode()), prefs);
        assert_eq!(
            Preferences::decode("accent=99\nfavorite=NotAWidget"),
            Preferences::default()
        );
    }
}
