//! Ikona w pasku menu i jej menu.

use fogoff::config::{BLUR_LEVELS, DIM_LEVELS, FADE_LEVELS, GRAY_LEVELS};
use fogoff::focus;
use fogoff::hotkey;
use fogoff::i18n::{fade_label, tr, Key, LANGS};
use objc2::rc::Retained;
use objc2::runtime::{ProtocolObject, Sel};
use objc2::{sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSControlStateValueOff, NSControlStateValueOn, NSEventModifierFlags, NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSStatusBar,
    NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{NSBundle, NSSize, NSString};

use crate::app::{Controller, State};

pub fn install(mtm: MainThreadMarker, delegate: &ProtocolObject<dyn NSMenuDelegate>) -> Retained<NSStatusItem> {
    let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(button) = status.button(mtm) {
        let icon = NSBundle::mainBundle()
            .pathForResource_ofType(Some(&NSString::from_str("menubar")), Some(&NSString::from_str("png")))
            .and_then(|path| NSImage::initWithContentsOfFile(NSImage::alloc(), &path));
        match icon {
            Some(icon) => {
                icon.setSize(NSSize::new(18.0, 18.0));
                icon.setTemplate(true);
                button.setImage(Some(&icon));
            }
            None => button.setTitle(&NSString::from_str("FogOff")),
        }
    }
    let menu = NSMenu::new(mtm);
    menu.setDelegate(Some(delegate));
    status.setMenu(Some(&menu));
    status
}

fn item(mtm: MainThreadMarker, title: &str, action: Option<Sel>, checked: bool) -> Retained<NSMenuItem> {
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            action,
            &NSString::from_str(""),
        )
    };
    item.setState(if checked { NSControlStateValueOn } else { NSControlStateValueOff });
    item
}

fn add(menu: &NSMenu, controller: &Controller, title: &str, action: Sel, checked: bool, tag: usize) {
    let entry = item(controller.mtm(), title, Some(action), checked);
    unsafe { entry.setTarget(Some(controller)) };
    entry.setTag(tag as isize);
    menu.addItem(&entry);
}

fn submenu(menu: &NSMenu, mtm: MainThreadMarker, title: &str, child: &NSMenu, checked: bool) {
    let parent = item(mtm, title, None, checked);
    parent.setSubmenu(Some(child));
    menu.addItem(&parent);
}

/// Podmenu: przełącznik „Włączony”, linia i poziomy.
fn levels(
    controller: &Controller,
    parent: &NSMenu,
    title: &str,
    on: bool,
    toggle: Sel,
    set: Sel,
    entries: impl Iterator<Item = (usize, String, bool)>,
    lang: fogoff::i18n::Lang,
) {
    let mtm = controller.mtm();
    let child = NSMenu::new(mtm);
    add(&child, controller, tr(lang, Key::Enabled), toggle, on, 0);
    child.addItem(&NSMenuItem::separatorItem(mtm));
    for (tag, label, checked) in entries {
        add(&child, controller, &label, set, on && checked, tag);
    }
    submenu(parent, mtm, title, &child, on);
}

fn key_equivalent(label: &str) -> String {
    match label {
        "Space" => " ".to_owned(),
        "↩" => "\r".to_owned(),
        "⇥" => "\t".to_owned(),
        other => other.to_lowercase(),
    }
}

fn modifier_flags(modifiers: u32) -> NSEventModifierFlags {
    [
        (hotkey::COMMAND, NSEventModifierFlags::Command),
        (hotkey::SHIFT, NSEventModifierFlags::Shift),
        (hotkey::OPTION, NSEventModifierFlags::Option),
        (hotkey::CONTROL, NSEventModifierFlags::Control),
    ]
    .into_iter()
    .filter(|(bit, _)| modifiers & bit != 0)
    .fold(NSEventModifierFlags::empty(), |all, (_, flag)| all | flag)
}

pub fn fill(controller: &Controller, menu: &NSMenu, state: &State) {
    let mtm = controller.mtm();
    let (config, lang) = (&state.config, state.lang());
    let t = |key| tr(lang, key);
    menu.removeAllItems();
    if !focus::trusted() {
        add(menu, controller, t(Key::GrantAccess), sel!(requestAccess:), false, 0);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    add(menu, controller, t(Key::Enabled), sel!(toggleEnabled:), config.enabled, 0);
    // Skrót pokazany po prawej, jak w każdym menu macOS.
    if let (Some(shortcut), Some(entry)) = (&config.shortcut, menu.itemAtIndex(menu.numberOfItems() - 1)) {
        entry.setKeyEquivalent(&NSString::from_str(&key_equivalent(&shortcut.label)));
        entry.setKeyEquivalentModifierMask(modifier_flags(shortcut.modifiers));
    }
    menu.addItem(&NSMenuItem::separatorItem(mtm));

    let dim = DIM_LEVELS.into_iter().map(|v| (usize::from(v), format!("{v}%"), config.dim == v));
    levels(controller, menu, t(Key::Dim), config.dim_on, sel!(toggleDim:), sel!(setDim:), dim, lang);

    if state.blur.is_some() {
        let names = [Key::BlurSubtle, Key::BlurLight, Key::BlurMedium, Key::BlurStrong];
        let blur = BLUR_LEVELS.into_iter().zip(names).map(|(v, key)| (usize::from(v), t(key).to_owned(), config.blur == v));
        levels(controller, menu, t(Key::Blur), config.blur_on, sel!(toggleBlur:), sel!(setBlur:), blur, lang);
    } else {
        menu.addItem(&item(mtm, t(Key::BlurUnavailable), None, false));
    }

    if state.caps().gray {
        let gray = GRAY_LEVELS.into_iter().map(|v| (usize::from(v), format!("{v}%"), config.gray == v));
        levels(controller, menu, t(Key::Grayscale), config.gray_on, sel!(toggleGray:), sel!(setGray:), gray, lang);
    } else {
        menu.addItem(&item(mtm, t(Key::GrayUnavailable), None, false));
    }

    let fade = NSMenu::new(mtm);
    for ms in FADE_LEVELS {
        add(&fade, controller, &fade_label(lang, ms), sel!(setFade:), config.fade_ms == ms, usize::from(ms));
    }
    submenu(menu, mtm, t(Key::Animation), &fade, config.fade_ms > 0);

    let focus_menu = NSMenu::new(mtm);
    add(&focus_menu, controller, t(Key::FocusEach), sel!(setMode:), !config.single, 0);
    add(&focus_menu, controller, t(Key::FocusOne), sel!(setMode:), config.single, 1);
    submenu(menu, mtm, t(Key::Focus), &focus_menu, false);

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&item(mtm, t(Key::Monitors), None, false));
    for (index, display) in state.displays.iter().enumerate() {
        add(menu, controller, &format!("  {}", display.name), sel!(toggleScreen:), config.screen_on(&display.key), index);
    }

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let shortcut = NSMenu::new(mtm);
    add(&shortcut, controller, t(Key::Record), sel!(recordShortcut:), false, 0);
    if config.shortcut.is_some() {
        add(&shortcut, controller, t(Key::Remove), sel!(removeShortcut:), false, 0);
    }
    submenu(menu, mtm, t(Key::Shortcut), &shortcut, config.shortcut.is_some());

    let languages = NSMenu::new(mtm);
    add(&languages, controller, t(Key::Automatic), sel!(setLang:), config.lang.is_none(), 0);
    languages.addItem(&NSMenuItem::separatorItem(mtm));
    for (index, option) in LANGS.into_iter().enumerate() {
        add(&languages, controller, option.native_name(), sel!(setLang:), config.lang == Some(option), index + 1);
    }
    submenu(menu, mtm, t(Key::Language), &languages, false);
    menu.addItem(&item(mtm, t(Key::Quit), Some(sel!(terminate:)), false));
}
