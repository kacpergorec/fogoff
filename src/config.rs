//! Ustawienia (dim i blur globalne, monitory wł./wył.), zapisywane w prostym pliku tekstowym.

use std::collections::BTreeSet;
use std::path::PathBuf;

pub const DIM_LEVELS: [u8; 5] = [10, 20, 30, 45, 60];
pub const BLUR_LEVELS: [u8; 4] = [3, 6, 10, 16];

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub dim_on: bool,
    pub dim: u8,
    pub blur_on: bool,
    pub blur: u8,
    pub disabled: BTreeSet<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self { enabled: true, dim_on: true, dim: 30, blur_on: false, blur: 6, disabled: BTreeSet::new() }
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
        let mut config = Config { enabled: false, blur_on: true, dim: 45, ..Config::default() };
        config.toggle_screen("1-2-3");
        assert_eq!(Config::parse(&config.serialize()), config);
    }

    #[test]
    fn broken_lines_are_ignored() {
        let config = Config::parse("dim 1 abc\nśmieci\nenabled 1\n");
        assert_eq!(config, Config::default());
    }
}
