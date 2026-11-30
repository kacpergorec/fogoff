//! Kontroler: reaguje na zdarzenia i ustawia nakładki.

use std::cell::{OnceCell, RefCell};
use std::ffi::c_void;

use block2::RcBlock;
use fogoff::backdrop::Backdrop;
use fogoff::config::{Config, Shortcut};
use fogoff::hotkey::{self, HotKey};
use fogoff::i18n::Lang;
use fogoff::focus::{self, AppWatcher};
use fogoff::logic::{self, Caps, Rect};
use fogoff::sys::{self, Blur};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventMask, NSMenu, NSMenuDelegate, NSMenuItem,
    NSScreen, NSStatusItem, NSWorkspace,
};
use objc2_foundation::{NSLocale, NSNotificationCenter, NSNumber, NSObject, NSObjectProtocol, NSString};

use crate::menu;
use crate::recorder::Recorder;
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
    /// Użytkownik kliknął w pulpit: nic nie przyciemniamy do kliknięcia w okno.
    desktop: bool,
    hotkey: Option<HotKey>,
    recorder: Option<Recorder>,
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

        #[unsafe(method(activated:))]
        fn activated(&self, _notification: Option<&AnyObject>) {
            if !finder_is_frontmost() {
                if let Ok(mut state) = self.ivars().state.try_borrow_mut() {
                    state.desktop = false;
                }
            }
            self.react();
        }

        // Klik w pulpit aktywuje Findera; chwilę później to potwierdzamy.
        #[unsafe(method(checkDesktop))]
        fn check_desktop(&self) {
            if finder_is_frontmost() {
                self.set_desktop(true);
            }
        }

        #[unsafe(method(recordShortcut:))]
        fn record_shortcut(&self, _item: &NSMenuItem) {
            self.record();
        }

        #[unsafe(method(removeShortcut:))]
        fn remove_shortcut(&self, _item: &NSMenuItem) {
            self.edit(|state| state.config.shortcut = None);
            self.register_shortcut();
        }

        // Po nagraniu: zamknięcie okienka poza jego własnym zdarzeniem.
        #[unsafe(method(closeRecorder))]
        fn close_recorder(&self) {
            let recorder = self.ivars().state.borrow_mut().recorder.take();
            drop(recorder);
            self.register_shortcut();
            self.refresh();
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
            self.toggle();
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

unsafe extern "C" fn on_hotkey(_: *mut c_void, _: *mut c_void, context: *mut c_void) -> i32 {
    // SAFETY: kontekstem jest kontroler, który żyje tyle co aplikacja.
    let controller = unsafe { &*context.cast::<Controller>() };
    controller.toggle();
    0
}

fn finder_is_frontmost() -> bool {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .and_then(|app| app.bundleIdentifier())
        .is_some_and(|id| id.to_string() == "com.apple.finder")
}

impl Controller {
    fn toggle(&self) {
        self.edit(|state| {
            state.config.enabled = !state.config.enabled;
            state.desktop = false;
        });
    }

    fn set_desktop(&self, desktop: bool) {
        {
            let Ok(mut state) = self.ivars().state.try_borrow_mut() else { return };
            if state.desktop == desktop {
                return;
            }
            state.desktop = desktop;
        }
        self.refresh();
    }

    /// Klik gdziekolwiek poza FogOff: pulpit odsłania, okno przywraca.
    fn clicked(&self) {
        let mtm = self.mtm();
        let point = NSEvent::mouseLocation();
        let screens = NSScreen::screens(mtm);
        let primary_height = screens.firstObject().map_or(0.0, |s| s.frame().size.height);
        let (x, y) = (point.x, primary_height - point.y);
        let visible = screens.iter().find_map(|screen| {
            let v = screen.visibleFrame();
            let rect = logic::flip(Rect { x: v.origin.x, y: v.origin.y, width: v.size.width, height: v.size.height }, primary_height);
            (x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height).then_some(rect)
        });
        // Poza widocznym obszarem (pasek menu, Dock) niczego nie zmieniamy.
        let Some(visible) = visible else { return };
        let windows = Self::windows();
        if logic::empty_desktop(x, y, visible, &windows) {
            let none: Option<&AnyObject> = None;
            unsafe {
                let _: () = msg_send![self, performSelector: sel!(checkDesktop), withObject: none, afterDelay: 0.15_f64];
            }
        } else {
            self.set_desktop(false);
        }
    }

    /// Zdarzenia myszy z innych aplikacji, bez odpytywania.
    fn watch_clicks(&self) {
        let context = (self as *const Self).cast::<Self>();
        let block = RcBlock::new(move |_event: std::ptr::NonNull<NSEvent>| {
            // SAFETY: kontroler żyje do końca procesu, zdarzenia przychodzą na głównym wątku.
            unsafe { &*context }.clicked();
        });
        let monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::LeftMouseDown, &block);
        // Monitor działa do końca procesu.
        std::mem::forget(monitor);
    }

    fn register_shortcut(&self) {
        let mut state = self.ivars().state.borrow_mut();
        state.hotkey = None;
        state.hotkey = state.config.shortcut.as_ref().and_then(|s| HotKey::register(s.code, s.modifiers));
    }

    fn record(&self) {
        let lang = self.ivars().state.borrow().lang();
        // Na czas nagrywania stary skrót nie może działać.
        self.ivars().state.borrow_mut().hotkey = None;
        let context = (self as *const Self).cast::<Self>();
        let recorder = Recorder::open(self.mtm(), lang, move |shortcut: Option<Shortcut>| {
            // SAFETY: jak wyżej.
            let controller = unsafe { &*context };
            if let Some(shortcut) = shortcut {
                controller.edit(|state| state.config.shortcut = Some(shortcut));
            }
            let none: Option<&AnyObject> = None;
            unsafe {
                let _: () = msg_send![controller, performSelector: sel!(closeRecorder), withObject: none, afterDelay: 0.0_f64];
            }
        });
        self.ivars().state.borrow_mut().recorder = recorder;
    }

    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let state = State { config: Config::load(), displays: Vec::new(), blur: Blur::load(), system_lang: system_lang(), watcher: None,
            animating: false, desktop: false, hotkey: None, recorder: None };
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
        let windows = if state.config.enabled && !state.desktop && focus::trusted() {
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
            "NSWorkspaceActiveSpaceDidChangeNotification",
            "NSWorkspaceDidHideApplicationNotification",
            "NSWorkspaceDidTerminateApplicationNotification",
        ] {
            self.listen(&workspace, name, sel!(changed:));
        }
        self.listen(&workspace, "NSWorkspaceDidActivateApplicationNotification", sel!(activated:));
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
    controller.watch_clicks();
    let context = Retained::as_ptr(&controller).cast_mut().cast::<c_void>();
    // SAFETY: kontroler żyje do końca procesu.
    if !unsafe { hotkey::install(on_hotkey, context) } {
        eprintln!("fogoff: nie udało się włączyć obsługi skrótu");
    }
    controller.register_shortcut();
    if !focus::trusted() {
        focus::request_trust();
    }
    controller.refresh();
    app.run();
}
