//! Powiadomienia o zmianach okien przez API Dostępności, bez odpytywania.

use std::ffi::c_void;
use std::ptr;

use objc2::rc::Retained;
use objc2_foundation::{NSDictionary, NSNumber, NSString};

type Ref = *const c_void;
pub type Callback = unsafe extern "C" fn(observer: Ref, element: Ref, notification: Ref, context: *mut c_void);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: Ref) -> u8;
    fn AXUIElementCreateApplication(pid: i32) -> Ref;
    fn AXUIElementSetMessagingTimeout(element: Ref, seconds: f32) -> i32;
    fn AXObserverCreate(pid: i32, callback: Callback, observer: *mut Ref) -> i32;
    fn AXObserverAddNotification(observer: Ref, element: Ref, notification: Ref, context: *mut c_void) -> i32;
    fn AXObserverGetRunLoopSource(observer: Ref) -> Ref;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: Ref;
    fn CFRunLoopGetMain() -> Ref;
    fn CFRunLoopAddSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRunLoopRemoveSource(run_loop: Ref, source: Ref, mode: Ref);
    fn CFRelease(value: Ref);
}

const NOTIFICATIONS: [&str; 7] = [
    "AXFocusedWindowChanged",
    "AXMainWindowChanged",
    "AXWindowCreated",
    "AXWindowMiniaturized",
    "AXWindowMoved",
    "AXWindowResized",
    "AXUIElementDestroyed",
];

/// NSString jest mostkowany z CFString.
fn cf(string: &NSString) -> Ref {
    (string as *const NSString).cast()
}

pub fn trusted() -> bool {
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Pokazuje systemową prośbę o uprawnienie, jeśli go brakuje.
pub fn request_trust() {
    let key = NSString::from_str("AXTrustedCheckOptionPrompt");
    let options: Retained<NSDictionary<NSString, NSNumber>> =
        NSDictionary::from_slices(&[&*key], &[&*NSNumber::new_bool(true)]);
    unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) };
}

/// Obserwator jednej aplikacji; zwalniany razem z nią.
pub struct AppWatcher {
    pub pid: i32,
    element: Ref,
    observer: Ref,
}

impl AppWatcher {
    /// # Safety
    /// `context` musi żyć dłużej niż obserwator.
    pub unsafe fn new(pid: i32, callback: Callback, context: *mut c_void) -> Option<Self> {
        unsafe {
            let element = AXUIElementCreateApplication(pid);
            if element.is_null() {
                return None;
            }
            // Zawieszona aplikacja nie może zablokować FogOff.
            AXUIElementSetMessagingTimeout(element, 0.2);
            let mut observer = ptr::null();
            if AXObserverCreate(pid, callback, &mut observer) != 0 {
                CFRelease(element);
                return None;
            }
            let mut added = 0;
            for name in NOTIFICATIONS {
                let name = NSString::from_str(name);
                added += i32::from(AXObserverAddNotification(observer, element, cf(&name), context) == 0);
            }
            CFRunLoopAddSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(observer), kCFRunLoopCommonModes);
            let watcher = Self { pid, element, observer };
            // Świeżo uruchomiona aplikacja bywa niegotowa: spróbujemy przy następnym zdarzeniu.
            (added > 0).then_some(watcher)
        }
    }
}

impl Drop for AppWatcher {
    fn drop(&mut self) {
        unsafe {
            CFRunLoopRemoveSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(self.observer), kCFRunLoopCommonModes);
            CFRelease(self.observer);
            CFRelease(self.element);
        }
    }
}
