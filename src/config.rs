//! Ustawienia (dim i blur globalne, monitory wł./wył.), zapisywane w prostym pliku tekstowym.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::hotkey;
use crate::i18n::Lang;

pub const DIM_LEVELS: [u8; 5] = [10, 20, 30, 45, 60];
pub const BLUR_LEVELS: [u8; 4] = [3, 6, 10, 16];
pub const GRAY_LEVELS: [u8; 4] = [25, 50, 75, 100];
/// Czas pojawiania się przyciemnienia i blura w ms; 0 = od razu.
pub const FADE_LEVELS: [u16; 5] = [0, 50, 100, 300, 1000];

/// Globalny skrót włącz/wyłącz.
#[derive(Debug, Clone, PartialEq)]
pub struct Shortcut {
    pub code: u16,
    /// Modyfikatory w zapisie Carbon.
    pub modifiers: u32,
    /// Nazwa klawisza do pokazania w menu.
    pub label: String,
}

impl Default for Shortcut {
    /// ⌃⌥⌘F
    fn default() -> Self {
        Self { code: 3, modifiers: hotkey::CONTROL | hotkey::OPTION | hotkey::COMMAND, label: "F".to_owned() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub dim_on: bool,
    pub dim: u8,
    pub blur_on: bool,
    pub blur: u8,
    pub gray_on: bool,
    pub gray: u8,
    /// Jedno jasne okno na całym Macu zamiast po jednym na monitor.
    pub single: bool,
    pub fade_ms: u16,
    /// `None` = język z systemu.
    pub lang: Option<Lang>,
    /// `None` = bez skrótu.
    pub shortcut: Option<Shortcut>,
    pub disabled: BTreeSet<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self { enabled: true, dim_on: true, dim: 30, blur_on: false, blur: 6, gray_on: false, gray: 50, single: false, fade_ms: 100, lang: None, shortcut: Some(Shortcut::default()), disabled: BTreeSet::new() }
    }
}

impl Config {
    /// Nowy monitor jest domyślnie włączony.
    pub fn screen_on(&self, id: &str) -> bool {
        !self.disabled.contains(id)
    }

    pub fn toggle_screen(&mut self, id: &str) {
        if !self.disabled.remove(id) {
            self.disabled.insert(id.to_owned());
        }
    }

    pub fn parse(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts.as_slice() {
                ["enabled", value] => config.enabled = *value != "0",
                ["dim", on, level] => {
                    if let Ok(level) = level.parse::<u8>() {
                        config.dim_on = *on != "0";
                        config.dim = level.min(90);
                    }
                }
                ["blur", on, level] => {
                    if let Ok(level) = level.parse::<u8>() {
                        config.blur_on = *on != "0";
                        config.blur = level.min(40);
                    }
                }
                ["gray", on, level] => {
                    if let Ok(level) = level.parse::<u8>() {
                        config.gray_on = *on != "0";
                        config.gray = level.min(100);
                    }
                }
                ["shortcut", "none"] => config.shortcut = None,
                ["shortcut", code, modifiers, label] => {
                    if let (Ok(code), Ok(modifiers)) = (code.parse(), modifiers.parse()) {
                        config.shortcut = Some(Shortcut { code, modifiers, label: (*label).to_owned() });
                    }
                }
                ["lang", code] => config.lang = Lang::from_code(code),
                ["single", value] => config.single = *value != "0",
                ["fade", ms] => {
                    if let Ok(ms) = ms.parse::<u16>() {
                        config.fade_ms = ms.min(2000);
                    }
                }
                ["off", id] => {
                    config.disabled.insert((*id).to_owned());
                }
                _ => {}
            }
        }
        config
    }

    pub fn serialize(&self) -> String {
        let mut text = format!(
            "enabled {}\ndim {} {}\nblur {} {}\n",
            u8::from(self.enabled),
            u8::from(self.dim_on),
            self.dim,
            u8::from(self.blur_on),
            self.blur
        );
        text += &format!("gray {} {}\n", u8::from(self.gray_on), self.gray);
        text += &format!("single {}\nfade {}\n", u8::from(self.single), self.fade_ms);
        if let Some(lang) = self.lang {
            text += &format!("lang {}\n", lang.code());
        }
        match &self.shortcut {
            Some(s) => text += &format!("shortcut {} {} {}\n", s.code, s.modifiers, s.label),
            None => text += "shortcut none\n",
        }
        for id in &self.disabled {
            text += &format!("off {id}\n");
        }
        text
    }

    fn path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join("Library/Application Support/fogoff/settings.txt"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, self.serialize()));
        if let Err(error) = written {
            eprintln!("fogoff: nie zapisano ustawień: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_screen_is_on_and_can_be_toggled() {
        let mut config = Config::default();
        assert!(config.screen_on("a"));
        config.toggle_screen("a");
        assert!(!config.screen_on("a"));
        config.toggle_screen("a");
        assert!(config.screen_on("a"));
    }

    #[test]
    fn settings_survive_round_trip() {
        let mut config = Config { enabled: false, blur_on: true, dim: 45, single: true, fade_ms: 300, gray_on: true, gray: 75, lang: Some(Lang::De), ..Config::default() };
        config.toggle_screen("1-2-3");
        assert_eq!(Config::parse(&config.serialize()), config);
    }

    #[test]
    fn shortcut_can_be_changed_or_removed() {
        let custom = Shortcut { code: 49, modifiers: hotkey::OPTION, label: "Space".to_owned() };
        for shortcut in [Some(custom), None] {
            let config = Config { shortcut, ..Config::default() };
            assert_eq!(Config::parse(&config.serialize()), config);
        }
    }

    #[test]
    fn broken_lines_are_ignored() {
        let config = Config::parse("dim 1 abc\nśmieci\nenabled 1\n");
        assert_eq!(config, Config::default());
    }
}
