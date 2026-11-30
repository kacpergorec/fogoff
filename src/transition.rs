//! Przejście między oknami na jednym monitorze.
//!
//! Nowe aktywne okno jest jasne od razu. Poprzednie przyciemnia się płynnie, ale
//! tylko ono: tło reszty ekranu trzyma stała nakładka `main`, a `spare` rośnie
//! wyłącznie nad starym oknem. Dzięki temu reszta nie mruga w trakcie animacji.

use std::time::Instant;

use crate::logic::{self, Look, Rect};
use crate::overlay::Overlay;
use crate::sys::Blur;
use objc2::MainThreadMarker;
use objc2_foundation::{NSPoint, NSRect, NSSize};

fn ns(rect: Rect) -> NSRect {
    NSRect::new(NSPoint::new(rect.x, rect.y), NSSize::new(rect.width, rect.height))
}

#[derive(Clone, Copy)]
struct Fade {
    start: Instant,
    /// `true`: `spare` przykrywa tylko stare okno, `main` zostaje; `false`: cały ekran rośnie od zera.
    over_old_window: bool,
}

pub struct Transition {
    main: Overlay,
    spare: Overlay,
    /// Ekran w układzie AppKit (do ustawiania okien) i CoreGraphics (do porównań).
    frame: NSRect,
    screen: Rect,
    primary_height: f64,
    target: Option<u32>,
    look: Look,
    shown: bool,
    fade: Option<Fade>,
}

impl Transition {
    pub fn new(mtm: MainThreadMarker, frame: NSRect, screen: Rect, primary_height: f64) -> Self {
        let (main, spare) = (Overlay::new(mtm, frame), Overlay::new(mtm, frame));
        let look = Look { dim: 0.0, radius: 0, gray: 0.0 };
        Self { main, spare, frame, screen, primary_height, target: None, look, shown: false, fade: None }
    }

    pub fn hide(&mut self) {
        self.main.hide();
        self.spare.hide();
        self.target = None;
        self.shown = false;
        self.fade = None;
    }

    pub fn show(&mut self, window: u32, look: Look, duration_ms: u16, blur: Option<Blur>, windows: &[(u32, Rect)]) {
        self.look = look;
        if self.target != Some(window) {
            self.finish(blur);
            let old_rect = self
                .target
                .and_then(|old| windows.iter().find(|(number, _)| *number == old))
                .and_then(|(_, rect)| logic::intersect(*rect, self.screen));
            self.target = Some(window);
            match (self.shown, old_rect) {
                _ if duration_ms == 0 => {
                    self.main.set_frame(self.frame);
                    self.spare.hide();
                    self.main.style(look, 1.0, blur);
                    self.main.order_below(window);
                }
                (true, Some(old)) => {
                    self.spare.set_frame(ns(logic::flip(old, self.primary_height)));
                    self.spare.style(look, 0.0, blur);
                    self.spare.order_below(window);
                    self.fade = Some(Fade { start: Instant::now(), over_old_window: true });
                    self.main.style(look, 1.0, blur);
                }
                (true, None) => {
                    // Stare okno zniknęło: reszta ekranu zostaje przyciemniona bez animacji.
                    self.main.style(look, 1.0, blur);
                    self.main.order_below(window);
                }
                (false, _) => {
                    self.spare.set_frame(self.frame);
                    self.spare.style(look, 0.0, blur);
                    self.spare.order_below(window);
                    self.fade = Some(Fade { start: Instant::now(), over_old_window: false });
                }
            }
            self.shown = true;
        }
        match self.fade {
            // Tło reszty zostaje pod starym oknem, nad nim rośnie tylko `spare`.
            Some(_) => self.spare.order_below(window),
            None => {
                self.main.order_below(window);
                self.main.style(look, 1.0, blur);
            }
        }
        self.step(duration_ms, blur);
    }

    /// Jedna klatka; `true`, gdy animacja jeszcze trwa.
    pub fn step(&mut self, duration_ms: u16, blur: Option<Blur>) -> bool {
        let Some(fade) = self.fade else { return false };
        let progress = logic::fade(fade.start.elapsed().as_secs_f64() * 1000.0, duration_ms);
        if progress >= 1.0 {
            self.finish(blur);
            return false;
        }
        self.spare.style(self.look, progress, blur);
        true
    }

    /// Kończy animację od razu: nakładka z `spare` obejmuje cały ekran i zastępuje `main`.
    fn finish(&mut self, blur: Option<Blur>) {
        let Some(fade) = self.fade.take() else { return };
        if fade.over_old_window {
            self.spare.set_frame(self.frame);
        }
        self.spare.style(self.look, 1.0, blur);
        self.main.hide();
        std::mem::swap(&mut self.main, &mut self.spare);
    }
}
