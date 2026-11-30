//! Kontroler: reaguje na zdarzenia i ustawia nakładki.

use std::cell::{OnceCell, RefCell};
use std::ffi::c_void;

use fogoff::backdrop::Backdrop;
use fogoff::config::Config;
use fogoff::i18n::Lang;
use fogoff::focus::{self, AppWatcher};
use fogoff::logic::{self, Caps, Rect};
use fogoff::sys::{self, Blur};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuDelegate, NSMenuItem, NSScreen, NSStatusItem,
    NSWorkspace,
};
use objc2_foundation::{NSLocale, NSNotificationCenter, NSNumber, NSObject, NSObjectProtocol, NSString};

use crate::menu;
use fogoff::transition::Transition;

pub struct Display {
    pub key: String,
    pub name: String,
    frame: Rect,
    transition: Transition,
}

pub struct State {
    pub config: Config,
    pub displays: Vec<Display>,
    pub blur: Option<Blur>,
    system_lang: Lang,
    watcher: Option<AppWatcher>,
    animating: bool,
}

impl State {
    pub fn lang(&self) -> Lang {
        self.config.lang.unwrap_or(self.system_lang)
    }

    pub fn caps(&self) -> Caps {
        Caps { blur: self.blur.is_some(), gray: Backdrop::available() }
    }
}

pub struct Ivars {
    state: RefCell<State>,
    status: OnceCell<Retained<NSStatusItem>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "FogOffController"]
    #[ivars = Ivars]
    pub struct Controller;

    unsafe impl NSObjectProtocol for Controller {}

    unsafe impl NSMenuDelegate for Controller {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            self.refresh();
            menu::fill(self, menu, &self.ivars().state.borrow());
        }
    }

    impl Controller {
        #[unsafe(method(changed:))]
        fn changed(&self, _notification: Option<&AnyObject>) {
            self.react();
        }

        #[unsafe(method(screensChanged:))]
        fn screens_changed(&self, _notification: Option<&AnyObject>) {
            self.rebuild_displays();
            self.refresh();
        }

        #[unsafe(method(frame))]
        fn frame(&self) {
            let Ok(mut state) = self.ivars().state.try_borrow_mut() else {
                self.next_frame();
                return;
            };
            let state = &mut *state;
            let mut running = false;
            for display in &mut state.displays {
                running |= display.transition.step(state.config.fade_ms, state.blur);
            }
            state.animating = running;
            if running {
                self.next_frame();
            }
        }

        #[unsafe(method(settle))]
        fn settle(&self) {
            self.refresh();
        }

        #[unsafe(method(toggleEnabled:))]
        fn toggle_enabled(&self, _item: &NSMenuItem) {
            self.edit(|state| state.config.enabled = !state.config.enabled);
        }

        #[unsafe(method(toggleDim:))]
        fn toggle_dim(&self, _item: &NSMenuItem) {
            self.edit(|state| state.config.dim_on = !state.config.dim_on);
        }

        // Tag pozycji menu: poziom albo numer monitora.
        #[unsafe(method(setDim:))]
        fn set_dim(&self, item: &NSMenuItem) {
            let level = item.tag() as u8;
            self.edit(|state| {
                state.config.dim = level;
                state.config.dim_on = true;
            });
        }

        #[unsafe(method(toggleBlur:))]
        fn toggle_blur(&self, _item: &NSMenuItem) {
            self.edit(|state| state.config.blur_on = !state.config.blur_on);
        }

        #[unsafe(method(setBlur:))]
        fn set_blur(&self, item: &NSMenuItem) {
            let level = item.tag() as u8;
            self.edit(|state| {
                state.config.blur = level;
                state.config.blur_on = true;
            });
        }

        #[unsafe(method(setFade:))]
        fn set_fade(&self, item: &NSMenuItem) {
            let ms = item.tag() as u16;
            self.edit(|state| state.config.fade_ms = ms);
        }

        #[unsafe(method(toggleGray:))]
        fn toggle_gray(&self, _item: &NSMenuItem) {
            self.edit(|state| state.config.gray_on = !state.config.gray_on);
        }

        #[unsafe(method(setGray:))]
        fn set_gray(&self, item: &NSMenuItem) {
            let level = item.tag() as u8;
            self.edit(|state| {
                state.config.gray = level;
                state.config.gray_on = true;
            });
        }

        // Tag: numer języka + 1, 0 = automatycznie.
        #[unsafe(method(setLang:))]
        fn set_lang(&self, item: &NSMenuItem) {
            let lang = usize::try_from(item.tag()).ok().and_then(|n| n.checked_sub(1)).and_then(|n| fogoff::i18n::LANGS.get(n).copied());
            self.edit(|state| state.config.lang = lang);
        }

        // Tag: 1 = jedno miejsce skupienia na całym Macu, 0 = po jednym na monitor.
        #[unsafe(method(setMode:))]
        fn set_mode(&self, item: &NSMenuItem) {
            let single = item.tag() == 1;
            self.edit(|state| state.config.single = single);
        }

        #[unsafe(method(toggleScreen:))]
        fn toggle_screen(&self, item: &NSMenuItem) {
            let index = item.tag() as usize;
            self.edit(|state| {
                if let Some(display) = state.displays.get(index) {
                    state.config.toggle_screen(&display.key);
                }
            });
        }

        #[unsafe(method(requestAccess:))]
        fn request_access(&self, _item: &NSMenuItem) {
            focus::request_trust();
        }
    }
);

unsafe extern "C" fn on_accessibility_event(_: *const c_void, _: *const c_void, _: *const c_void, context: *mut c_void) {
    // SAFETY: kontekstem jest kontroler, który żyje tyle co aplikacja.
    let controller = unsafe { &*context.cast::<Controller>() };
    controller.react();
}

impl Controller {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let state = State { config: Config::load(), displays: Vec::new(), blur: Blur::load(), system_lang: system_lang(), watcher: None, animating: false };
        let this = Self::alloc(mtm).set_ivars(Ivars { state: RefCell::new(state), status: OnceCell::new() });
        unsafe { msg_send![super(this), init] }
    }

    /// System potrafi przestawić okna chwilę po zdarzeniu, stąd dwie jednorazowe poprawki.
    fn react(&self) {
        self.refresh();
        let none: Option<&AnyObject> = None;
        unsafe {
            let _: () = msg_send![NSObject::class(), cancelPreviousPerformRequestsWithTarget: self, selector: sel!(settle), object: none];
            for delay in [0.08_f64, 0.3] {
                let _: () = msg_send![self, performSelector: sel!(settle), withObject: none, afterDelay: delay];
            }
        }
    }

    fn edit(&self, change: impl FnOnce(&mut State)) {
        {
            let mut state = self.ivars().state.borrow_mut();
            change(&mut state);
            state.config.save();
        }
        self.refresh();
    }

    fn rebuild_displays(&self) {
        let mtm = self.mtm();
        let screens = NSScreen::screens(mtm);
        let primary_height = screens.firstObject().map_or(0.0, |s| s.frame().size.height);
        let displays = screens
            .iter()
            .map(|screen| {
                let frame = screen.frame();
                let id = screen
                    .deviceDescription()
                    .objectForKey(&NSString::from_str("NSScreenNumber"))
                    .and_then(|value| value.downcast::<NSNumber>().ok())
                    .map_or(0, |number| number.unsignedIntValue());
                let rect = Rect { x: frame.origin.x, y: frame.origin.y, width: frame.size.width, height: frame.size.height };
                Display {
                    key: sys::display_key(id),
                    name: screen.localizedName().to_string(),
                    frame: logic::flip(rect, primary_height),
                    transition: Transition::new(mtm, frame, logic::flip(rect, primary_height), primary_height),
                }
            })
            .collect();
        let mut state = self.ivars().state.borrow_mut();
        state.displays.iter_mut().for_each(|d| d.transition.hide());
        state.displays = displays;
    }

    /// Podpina powiadomienia do aplikacji na pierwszym planie.
    fn watch_frontmost(&self, state: &mut State) {
        let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() else { return };
        let pid = app.processIdentifier();
        if pid != std::process::id() as i32 && state.watcher.as_ref().is_none_or(|w| w.pid != pid) {
            let context = (self as *const Self).cast_mut().cast::<c_void>();
            // SAFETY: kontroler żyje do końca procesu.
            state.watcher = unsafe { AppWatcher::new(pid, on_accessibility_event, context) };
        }
    }

    /// Zwykłe okna aplikacji od przodu do tyłu.
    fn windows() -> Vec<(u32, Rect)> {
        let own = std::process::id() as i32;
        sys::window_list()
            .into_iter()
            .filter(|w| w.layer == 0 && w.pid != own && w.alpha > 0.0 && w.width >= 100.0 && w.height >= 60.0)
            .map(|w| (w.number, Rect { x: w.x, y: w.y, width: w.width, height: w.height }))
            .collect()
    }

    fn refresh(&self) {
        // Zdarzenie w trakcie obsługi poprzedniego pomijamy.
        let Ok(mut state) = self.ivars().state.try_borrow_mut() else { return };
        let windows = if state.config.enabled && focus::trusted() {
            self.watch_frontmost(&mut state);
            Self::windows()
        } else {
            Vec::new()
        };
        let state = &mut *state;
        let caps = state.caps();
        for display in &mut state.displays {
            // Jedno miejsce skupienia: wszystkie monitory idą za oknem z samej góry.
            let top = if state.config.single {
                windows.first().copied()
            } else {
                logic::top_window(&windows, display.frame)
            };
            let look = logic::appearance(
                &state.config,
                &display.key,
                top.map(|(_, rect)| rect),
                display.frame,
                caps,
            );
            match (look, top) {
                (Some(look), Some((number, _))) => {
                    display.transition.show(number, look, state.config.fade_ms, state.blur, &windows);
                }
                _ => display.transition.hide(),
            }
        }
        // Klatki liczymy tylko w trakcie animacji.
        if !state.animating && state.config.fade_ms > 0 {
            state.animating = true;
            self.next_frame();
        }
    }

    fn next_frame(&self) {
        let none: Option<&AnyObject> = None;
        unsafe {
            let _: () = msg_send![self, performSelector: sel!(frame), withObject: none, afterDelay: 1.0_f64 / 60.0];
        }
    }

    fn observe(&self) {
        let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
        for name in [
            "NSWorkspaceDidActivateApplicationNotification",
            "NSWorkspaceActiveSpaceDidChangeNotification",
            "NSWorkspaceDidHideApplicationNotification",
            "NSWorkspaceDidTerminateApplicationNotification",
        ] {
            self.listen(&workspace, name, sel!(changed:));
        }
        self.listen(
            &NSNotificationCenter::defaultCenter(),
            "NSApplicationDidChangeScreenParametersNotification",
            sel!(screensChanged:),
        );
    }

    fn listen(&self, center: &NSNotificationCenter, name: &str, selector: Sel) {
        unsafe { center.addObserver_selector_name_object(self, selector, Some(&NSString::from_str(name)), None) };
    }
}

fn system_lang() -> Lang {
    NSLocale::preferredLanguages()
        .firstObject()
        .map_or(Lang::En, |tag| Lang::from_system_tag(&tag.to_string()))
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("główny wątek");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let controller = Controller::new(mtm);
    let status = menu::install(mtm, ProtocolObject::from_ref(&*controller));
    let _ = controller.ivars().status.set(status);
    controller.rebuild_displays();
    controller.observe();
    if !focus::trusted() {
        focus::request_trust();
    }
    controller.refresh();
    app.run();
}
