//! Małe okienko do nagrania własnego skrótu. Esc anuluje.

use std::ptr::NonNull;

use block2::RcBlock;
use fogoff::config::Shortcut;
use fogoff::hotkey;
use fogoff::i18n::{tr, Key, Lang};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSEvent, NSEventMask, NSEventModifierFlags, NSPanel, NSTextAlignment,
    NSTextField, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const ESCAPE: u16 = 53;

pub struct Recorder {
    panel: Retained<NSPanel>,
    monitor: Retained<AnyObject>,
}

impl Drop for Recorder {
    fn drop(&mut self) {
        unsafe { NSEvent::removeMonitor(&self.monitor) };
        self.panel.orderOut(None);
    }
}

/// Czytelna nazwa klawisza dla kodów bez własnego znaku.
fn key_label(code: u16, characters: &str) -> Option<String> {
    let named = match code {
        36 => "↩",
        48 => "⇥",
        49 => "Space",
        51 => "⌫",
        123 => "←",
        124 => "→",
        125 => "↓",
        126 => "↑",
        _ => "",
    };
    if !named.is_empty() {
        return Some(named.to_owned());
    }
    let label = characters.trim().to_uppercase();
    (!label.is_empty() && label.chars().all(|c| !c.is_control() && !c.is_whitespace())).then_some(label)
}

fn shortcut_from(event: &NSEvent) -> Option<Shortcut> {
    let flags = event.modifierFlags();
    let mut modifiers = 0;
    for (flag, value) in [
        (NSEventModifierFlags::Command, hotkey::COMMAND),
        (NSEventModifierFlags::Shift, hotkey::SHIFT),
        (NSEventModifierFlags::Option, hotkey::OPTION),
        (NSEventModifierFlags::Control, hotkey::CONTROL),
    ] {
        if flags.contains(flag) {
            modifiers |= value;
        }
    }
    // Sam Shift nie wystarczy: przechwytywałby zwykłe pisanie.
    if modifiers & (hotkey::COMMAND | hotkey::OPTION | hotkey::CONTROL) == 0 {
        return None;
    }
    let characters = event.charactersIgnoringModifiers().map(|s| s.to_string()).unwrap_or_default();
    Some(Shortcut { code: event.keyCode(), modifiers, label: key_label(event.keyCode(), &characters)? })
}

impl Recorder {
    /// `done(None)` = anulowano.
    pub fn open(mtm: MainThreadMarker, lang: Lang, done: impl Fn(Option<Shortcut>) + 'static) -> Option<Self> {
        let size = NSSize::new(360.0, 90.0);
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), size),
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            false,
        );
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setTitle(&NSString::from_str("FogOff"));
        let label = NSTextField::labelWithString(&NSString::from_str(tr(lang, Key::PressShortcut)), mtm);
        label.setFrame(NSRect::new(NSPoint::new(10.0, 34.0), NSSize::new(340.0, 22.0)));
        label.setAlignment(NSTextAlignment::Center);
        panel.contentView()?.addSubview(&label);

        let block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: AppKit podaje żywe zdarzenie na czas wywołania.
            let event = unsafe { event.as_ref() };
            if event.keyCode() == ESCAPE {
                done(None);
            } else if let Some(shortcut) = shortcut_from(event) {
                done(Some(shortcut));
            }
            std::ptr::null_mut()
        });
        let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &block) }?;

        panel.center();
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        panel.makeKeyAndOrderFront(None);
        Some(Self { panel, monitor })
    }
}
