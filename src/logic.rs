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

/// `Some((dim, promień))`, gdy nakładka ma być widoczna.
pub fn appearance(config: &Config, screen_id: &str, focused: Option<Rect>, screen: Rect, blur_available: bool) -> Option<(f64, u32)> {
    let focused = focused?;
    if !config.enabled || !config.screen_on(screen_id) || covers(focused, screen) {
        return None;
    }
    let dim = if config.dim_on { f64::from(config.dim) / 100.0 } else { 0.0 };
    let radius = if config.blur_on && blur_available { u32::from(config.blur) } else { 0 };
    (dim > 0.0 || radius > 0).then_some((dim, radius))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 };
    const WINDOW: Rect = Rect { x: 10.0, y: 30.0, width: 800.0, height: 600.0 };

    fn look(config: &Config, focused: Option<Rect>, screen: Rect) -> Option<(f64, u32)> {
        appearance(config, "a", focused, screen, true)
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
        assert_eq!(appearance(&config, "a", Some(WINDOW), SCREEN, true), None);
        assert_eq!(appearance(&config, "b", Some(WINDOW), SCREEN, true), Some((0.3, 0)));
    }

    #[test]
    fn hidden_on_screen_covered_by_fullscreen_window_only() {
        let second = Rect { x: 1920.0, ..SCREEN };
        assert_eq!(look(&Config::default(), Some(SCREEN), SCREEN), None);
        assert_eq!(look(&Config::default(), Some(SCREEN), second), Some((0.3, 0)));
    }

    #[test]
    fn maximized_window_below_menu_bar_is_not_fullscreen() {
        assert!(!covers(Rect { y: 25.0, height: 1055.0, ..SCREEN }, SCREEN));
    }

    #[test]
    fn blur_needs_system_support_and_off_both_hides() {
        let blur_only = Config { dim_on: false, blur_on: true, ..Config::default() };
        assert_eq!(look(&blur_only, Some(WINDOW), SCREEN), Some((0.0, 6)));
        assert_eq!(appearance(&blur_only, "a", Some(WINDOW), SCREEN, false), None);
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
    fn flips_screen_below_primary() {
        let below = Rect { y: -900.0, height: 900.0, ..SCREEN };
        assert_eq!(flip(below, 1080.0).y, 1080.0);
    }
}
