//! Teksty menu w kilku językach. Wybór: automatycznie z systemu albo ręcznie.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Pl,
    De,
    Es,
    Fr,
}

pub const LANGS: [Lang; 5] = [Lang::En, Lang::Pl, Lang::De, Lang::Es, Lang::Fr];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Pl => "pl",
            Self::De => "de",
            Self::Es => "es",
            Self::Fr => "fr",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        LANGS.into_iter().find(|lang| lang.code() == code)
    }

    /// Nazwa w jej własnym języku.
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Pl => "Polski",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::Fr => "Français",
        }
    }

    /// Z tagu systemowego, np. `pl-PL`; nieznany język daje angielski.
    pub fn from_system_tag(tag: &str) -> Self {
        Self::from_code(tag.split(['-', '_']).next().unwrap_or("")).unwrap_or(Self::En)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Key {
    Enabled,
    Dim,
    Blur,
    Grayscale,
    Animation,
    Focus,
    FocusOne,
    FocusEach,
    Monitors,
    Language,
    Automatic,
    Quit,
    GrantAccess,
    BlurUnavailable,
    GrayUnavailable,
    Off,
    BlurSubtle,
    BlurLight,
    BlurMedium,
    BlurStrong,
    Shortcut,
    Record,
    Remove,
    PressShortcut,
}

const COUNT: usize = 24;

const EN: [&str; COUNT] = [
    "Enabled", "Dim", "Blur", "Grayscale", "Animation", "Focus", "One for the whole Mac", "One per monitor",
    "Monitors", "Language", "Automatic", "Quit FogOff", "Allow Accessibility…", "Blur unavailable on this macOS",
    "Grayscale unavailable", "Off", "Subtle", "Light", "Medium", "Strong", "Shortcut", "Record…", "Remove", "Press a shortcut (Esc cancels)",
];
const PL: [&str; COUNT] = [
    "Włączony", "Przyciemnienie", "Blur", "Skala szarości", "Animacja", "Skupienie", "Jedno na cały Mac",
    "Po jednym na monitor", "Monitory", "Język", "Automatycznie", "Zakończ FogOff", "Nadaj uprawnienie Dostępność…",
    "Blur niedostępny w tym macOS", "Skala szarości niedostępna", "Bez", "Delikatny", "Lekki", "Średni", "Mocny", "Skrót", "Nagraj…", "Usuń", "Naciśnij skrót (Esc anuluje)",
];
const DE: [&str; COUNT] = [
    "Aktiv", "Abdunkeln", "Weichzeichnen", "Graustufen", "Animation", "Fokus", "Einer für den ganzen Mac",
    "Einer pro Monitor", "Monitore", "Sprache", "Automatisch", "FogOff beenden", "Bedienungshilfen erlauben…",
    "Weichzeichnen unter diesem macOS nicht verfügbar", "Graustufen nicht verfügbar", "Aus", "Dezent", "Leicht",
    "Mittel", "Stark", "Kurzbefehl", "Aufnehmen…", "Entfernen", "Kurzbefehl drücken (Esc bricht ab)",
];
const ES: [&str; COUNT] = [
    "Activado", "Atenuar", "Desenfoque", "Escala de grises", "Animación", "Enfoque", "Uno para todo el Mac",
    "Uno por monitor", "Monitores", "Idioma", "Automático", "Salir de FogOff", "Permitir Accesibilidad…",
    "Desenfoque no disponible en este macOS", "Escala de grises no disponible", "Sin", "Sutil", "Ligero", "Medio",
    "Fuerte", "Atajo", "Grabar…", "Quitar", "Pulsa un atajo (Esc cancela)",
];
const FR: [&str; COUNT] = [
    "Activé", "Assombrir", "Flou", "Niveaux de gris", "Animation", "Focus", "Un pour tout le Mac", "Un par écran",
    "Écrans", "Langue", "Automatique", "Quitter FogOff", "Autoriser l’accessibilité…", "Flou indisponible sous ce macOS",
    "Niveaux de gris indisponibles", "Aucune", "Subtil", "Léger", "Moyen", "Fort", "Raccourci", "Enregistrer…", "Supprimer", "Tapez un raccourci (Échap annule)",
];

pub fn tr(lang: Lang, key: Key) -> &'static str {
    let table = match lang {
        Lang::En => &EN,
        Lang::Pl => &PL,
        Lang::De => &DE,
        Lang::Es => &ES,
        Lang::Fr => &FR,
    };
    table[key as usize]
}

/// Czas animacji, np. `0,05 s` (kropka po angielsku).
pub fn fade_label(lang: Lang, ms: u16) -> String {
    if ms == 0 {
        return tr(lang, Key::Off).to_owned();
    }
    let seconds = (f64::from(ms) / 1000.0).to_string();
    let seconds = if lang == Lang::En { seconds } else { seconds.replace('.', ",") };
    format!("{seconds} s")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_text() {
        for lang in LANGS {
            for key in [Key::Enabled, Key::BlurStrong, Key::Quit, Key::GrayUnavailable] {
                assert!(!tr(lang, key).is_empty());
            }
            let table = [tr(lang, Key::Off), tr(lang, Key::BlurSubtle)];
            assert!(table.iter().all(|text| !text.is_empty()));
        }
        // Ostatni klucz wskazuje ostatnią pozycję tabel.
        assert_eq!(tr(Lang::Pl, Key::BlurStrong), "Mocny");
        assert_eq!(tr(Lang::Pl, Key::PressShortcut), "Naciśnij skrót (Esc anuluje)");
        assert_eq!(tr(Lang::En, Key::Enabled), "Enabled");
    }

    #[test]
    fn system_tags_map_to_languages() {
        assert_eq!(Lang::from_system_tag("pl-PL"), Lang::Pl);
        assert_eq!(Lang::from_system_tag("de_AT"), Lang::De);
        assert_eq!(Lang::from_system_tag("ja-JP"), Lang::En);
    }

    #[test]
    fn fade_labels_use_local_decimal_separator() {
        assert_eq!(fade_label(Lang::Pl, 50), "0,05 s");
        assert_eq!(fade_label(Lang::En, 100), "0.1 s");
        assert_eq!(fade_label(Lang::Fr, 1000), "1 s");
        assert_eq!(fade_label(Lang::De, 0), "Aus");
    }
}
