//! Przezroczyste okno nakładki na jeden monitor.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSWindow, NSWindowCollectionBehavior, NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::NSRect;

use crate::backdrop::Backdrop;
use crate::logic::Look;
use crate::sys::Blur;

pub struct Overlay {
    window: Retained<NSWindow>,
    gray: Option<Backdrop>,
}

impl Overlay {
    pub fn new(mtm: MainThreadMarker, frame: NSRect) -> Self {
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                frame,
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setOpaque(false);
        window.setHasShadow(false);
        window.setIgnoresMouseEvents(true);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        let gray = window.contentView().and_then(|view| Backdrop::attach(&view, mtm));
        Self { window, gray }
    }

    pub fn set_frame(&self, frame: NSRect) {
        self.window.setFrame_display(frame, true);
    }

    /// `level` 0..1 to postęp animacji: z nim rosną przyciemnienie, blur i szarość.
    pub fn style(&self, look: Look, level: f64, blur: Option<Blur>) {
        let radius = (f64::from(look.radius) * level).round() as u32;
        // Blur działa tylko tam, gdzie okno nie jest całkiem przezroczyste.
        let alpha = if radius > 0 { (look.dim * level).max(0.01) } else { look.dim * level };
        let color = NSColor::blackColor().colorWithAlphaComponent(alpha);
        self.window.setBackgroundColor(Some(&color));
        if let Some(blur) = blur {
            blur.set(self.window.windowNumber(), radius);
        }
        if let Some(gray) = &self.gray {
            gray.set(look.gray * level);
        }
    }

    pub fn order_below(&self, window_number: u32) {
        self.window
            .orderWindow_relativeTo(NSWindowOrderingMode::Below, window_number as isize);
    }

    pub fn hide(&self) {
        self.window.orderOut(None);
    }

    pub fn number(&self) -> isize {
        self.window.windowNumber()
    }
}
