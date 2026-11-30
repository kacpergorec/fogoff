//! Czyste decyzje, bez API systemu. Współrzędne: lewy górny róg (CoreGraphics).

use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// AppKit liczy Y od dołu głównego monitora, CoreGraphics od góry.
pub fn flip(rect: Rect, primary_height: f64) -> Rect {
    Rect { y: primary_height - rect.y - rect.height, ..rect }
}

pub fn covers(window: Rect, screen: Rect) -> bool {
    window.x <= screen.x
        && window.y <= screen.y
        && window.x + window.width >= screen.x + screen.width
        && window.y + window.height >= screen.y + screen.height
}

/// Okno na wierzchu danego monitora: pierwsze (lista od przodu) ze środkiem na nim.
pub fn top_window(windows: &[(u32, Rect)], screen: Rect) -> Option<(u32, Rect)> {
    windows.iter().copied().find(|(_, w)| {
        let (x, y) = (w.x + w.width / 2.0, w.y + w.height / 2.0);
        x >= screen.x && x < screen.x + screen.width && y >= screen.y && y < screen.y + screen.height
    })
}

/// Czy klik trafił w pusty pulpit: poza paskiem menu i Dockiem, bez okna pod kursorem.
pub fn empty_desktop(x: f64, y: f64, visible: Rect, windows: &[(u32, Rect)]) -> bool {
    let inside = |r: Rect| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
    inside(visible) && !windows.iter().any(|(_, rect)| inside(*rect))
}

/// Część wspólna dwóch prostokątów.
pub fn intersect(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (right, bottom) = ((a.x + a.width).min(b.x + b.width), (a.y + a.height).min(b.y + b.height));
    (right > x && bottom > y).then_some(Rect { x, y, width: right - x, height: bottom - y })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub dim: f64,
    pub radius: u32,
    /// 0..1
    pub gray: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Caps {
    pub blur: bool,
    pub gray: bool,
}

/// Postęp pojawiania się (0..1) z łagodnym końcem.
pub fn fade(elapsed_ms: f64, duration_ms: u16) -> f64 {
    if duration_ms == 0 {
        return 1.0;
    }
    let left = 1.0 - (elapsed_ms / f64::from(duration_ms)).clamp(0.0, 1.0);
    1.0 - left * left * left
}

/// Wygląd nakładki, gdy nakładka ma być widoczna.
pub fn appearance(config: &Config, screen_id: &str, focused: Option<Rect>, screen: Rect, caps: Caps) -> Option<Look> {
    let focused = focused?;
    if !config.enabled || !config.screen_on(screen_id) || covers(focused, screen) {
        return None;
    }
    let dim = if config.dim_on { f64::from(config.dim) / 100.0 } else { 0.0 };
    let radius = if config.blur_on && caps.blur { u32::from(config.blur) } else { 0 };
    let gray = if config.gray_on && caps.gray { f64::from(config.gray) / 100.0 } else { 0.0 };
    (dim > 0.0 || radius > 0 || gray > 0.0).then_some(Look { dim, radius, gray })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 };
    const WINDOW: Rect = Rect { x: 10.0, y: 30.0, width: 800.0, height: 600.0 };

    const ALL: Caps = Caps { blur: true, gray: true };

    fn look(config: &Config, focused: Option<Rect>, screen: Rect) -> Option<Look> {
        appearance(config, "a", focused, screen, ALL)
    }

    fn dim(amount: f64) -> Option<Look> {
        Some(Look { dim: amount, radius: 0, gray: 0.0 })
    }

    #[test]
    fn hidden_without_focused_window_or_when_disabled() {
        let off = Config { enabled: false, ..Config::default() };
        assert_eq!(look(&Config::default(), None, SCREEN), None);
        assert_eq!(look(&off, Some(WINDOW), SCREEN), None);
    }

    #[test]
    fn switched_off_monitor_stays_clear_while_others_use_global_settings() {
        let mut config = Config::default();
        config.toggle_screen("a");
        assert_eq!(appearance(&config, "a", Some(WINDOW), SCREEN, ALL), None);
        assert_eq!(appearance(&config, "b", Some(WINDOW), SCREEN, ALL), dim(0.3));
    }

    #[test]
    fn hidden_on_screen_covered_by_fullscreen_window_only() {
        let second = Rect { x: 1920.0, ..SCREEN };
        assert_eq!(look(&Config::default(), Some(SCREEN), SCREEN), None);
        assert_eq!(look(&Config::default(), Some(SCREEN), second), dim(0.3));
    }

    #[test]
    fn maximized_window_below_menu_bar_is_not_fullscreen() {
        assert!(!covers(Rect { y: 25.0, height: 1055.0, ..SCREEN }, SCREEN));
    }

    #[test]
    fn blur_and_gray_need_system_support() {
        let both = Config { dim_on: false, blur_on: true, gray_on: true, gray: 50, ..Config::default() };
        assert_eq!(look(&both, Some(WINDOW), SCREEN), Some(Look { dim: 0.0, radius: 6, gray: 0.5 }));
        assert_eq!(appearance(&both, "a", Some(WINDOW), SCREEN, Caps { blur: false, gray: true }).map(|l| l.radius), Some(0));
        assert_eq!(appearance(&both, "a", Some(WINDOW), SCREEN, Caps { blur: false, gray: false }), None);
    }

    #[test]
    fn click_on_bare_desktop_only() {
        let visible = Rect { y: 25.0, height: 1000.0, ..SCREEN };
        let windows = [(1, WINDOW)];
        assert!(empty_desktop(1500.0, 500.0, visible, &windows));
        assert!(!empty_desktop(20.0, 40.0, visible, &windows), "okno pod kursorem");
        assert!(!empty_desktop(500.0, 5.0, visible, &windows), "pasek menu");
        assert!(!empty_desktop(500.0, 1060.0, visible, &windows), "Dock");
    }

    #[test]
    fn intersection_clips_to_screen() {
        let clipped = intersect(Rect { x: 1800.0, y: 10.0, width: 400.0, height: 100.0 }, SCREEN);
        assert_eq!(clipped, Some(Rect { x: 1800.0, y: 10.0, width: 120.0, height: 100.0 }));
        assert_eq!(intersect(Rect { x: 2000.0, ..WINDOW }, SCREEN), None);
    }

    #[test]
    fn every_monitor_has_its_own_top_window() {
        let second = Rect { x: 1920.0, ..SCREEN };
        let on_second = Rect { x: 2000.0, ..WINDOW };
        let windows = [(1, WINDOW), (2, on_second), (3, WINDOW)];
        assert_eq!(top_window(&windows, SCREEN), Some((1, WINDOW)));
        assert_eq!(top_window(&windows, second), Some((2, on_second)));
        assert_eq!(top_window(&windows[..1], second), None);
    }

    #[test]
    fn fade_is_instant_or_eases_to_full() {
        assert_eq!(fade(0.0, 0), 1.0);
        assert_eq!(fade(0.0, 100), 0.0);
        assert!(fade(50.0, 100) > 0.5);
        assert_eq!(fade(500.0, 100), 1.0);
    }

    #[test]
    fn flips_screen_below_primary() {
        let below = Rect { y: -900.0, height: 900.0, ..SCREEN };
        assert_eq!(flip(below, 1080.0).y, 1080.0);
    }
}
