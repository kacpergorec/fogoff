//! Ikona w pasku menu i jej menu.

use fogoff::config::{BLUR_LEVELS, DIM_LEVELS};
use fogoff::focus;
use objc2::rc::Retained;
use objc2::runtime::{ProtocolObject, Sel};
use objc2::{sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSControlStateValueOff, NSControlStateValueOn, NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSStatusBar,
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

pub fn fill(controller: &Controller, menu: &NSMenu, state: &State) {
    let mtm = controller.mtm();
    menu.removeAllItems();
    if !focus::trusted() {
        add(menu, controller, "Nadaj uprawnienie Dostępność…", sel!(requestAccess:), false, 0);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    add(menu, controller, "Włączony", sel!(toggleEnabled:), state.config.enabled, 0);
    menu.addItem(&NSMenuItem::separatorItem(mtm));

    let config = &state.config;
    let dim = NSMenu::new(mtm);
    add(&dim, controller, "Włączone", sel!(toggleDim:), config.dim_on, 0);
    dim.addItem(&NSMenuItem::separatorItem(mtm));
    for level in DIM_LEVELS {
        let checked = config.dim_on && config.dim == level;
        add(&dim, controller, &format!("{level}%"), sel!(setDim:), checked, usize::from(level));
    }
    submenu(menu, mtm, "Przyciemnienie", &dim, config.dim_on);

    if state.blur.is_some() {
        let blur = NSMenu::new(mtm);
        add(&blur, controller, "Włączony", sel!(toggleBlur:), config.blur_on, 0);
        blur.addItem(&NSMenuItem::separatorItem(mtm));
        for (level, label) in BLUR_LEVELS.into_iter().zip(["Delikatny", "Lekki", "Średni", "Mocny"]) {
            let checked = config.blur_on && config.blur == level;
            add(&blur, controller, label, sel!(setBlur:), checked, usize::from(level));
        }
        submenu(menu, mtm, "Blur", &blur, config.blur_on);
    } else {
        menu.addItem(&item(mtm, "Blur niedostępny w tym macOS", None, false));
    }

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    for (index, display) in state.displays.iter().enumerate() {
        add(menu, controller, &display.name, sel!(toggleScreen:), config.screen_on(&display.key), index);
    }

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let quit = item(mtm, "Zakończ FogOff", Some(sel!(terminate:)), false);
    menu.addItem(&quit);
}
