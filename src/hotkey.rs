//! Globalny skrót klawiszowy (Carbon `RegisterEventHotKey`): bez uprawnień i bez odpytywania.

use std::ffi::c_void;
use std::ptr;

type Ref = *mut c_void;
pub type Handler = unsafe extern "C" fn(next: Ref, event: Ref, context: *mut c_void) -> i32;

/// Modyfikatory w zapisie Carbon.
pub const COMMAND: u32 = 1 << 8;
pub const SHIFT: u32 = 1 << 9;
pub const OPTION: u32 = 1 << 11;
pub const CONTROL: u32 = 1 << 12;

#[repr(C)]
struct EventType {
    class: u32,
    kind: u32,
}

#[repr(C)]
struct HotKeyId {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> Ref;
    fn InstallEventHandler(target: Ref, handler: Handler, count: usize, types: *const EventType, context: *mut c_void, out: *mut Ref) -> i32;
    fn RegisterEventHotKey(code: u32, modifiers: u32, id: HotKeyId, target: Ref, options: u32, out: *mut Ref) -> i32;
    fn UnregisterEventHotKey(hotkey: Ref) -> i32;
}

/// # Safety
/// `context` musi żyć do końca procesu. Wywołać raz.
pub unsafe fn install(handler: Handler, context: *mut c_void) -> bool {
    // 'keyb', kEventHotKeyPressed
    let pressed = EventType { class: u32::from_be_bytes(*b"keyb"), kind: 5 };
    let mut out = ptr::null_mut();
    unsafe { InstallEventHandler(GetApplicationEventTarget(), handler, 1, &pressed, context, &mut out) == 0 }
}

/// Zarejestrowany skrót; wyrejestrowuje się przy zwolnieniu.
pub struct HotKey(Ref);

impl HotKey {
    /// `None`, gdy system odmówił (np. skrót zajęty).
    pub fn register(code: u16, modifiers: u32) -> Option<Self> {
        let id = HotKeyId { signature: u32::from_be_bytes(*b"FgOf"), id: 1 };
        let mut out = ptr::null_mut();
        let status = unsafe { RegisterEventHotKey(u32::from(code), modifiers, id, GetApplicationEventTarget(), 0, &mut out) };
        (status == 0 && !out.is_null()).then_some(Self(out))
    }
}

impl Drop for HotKey {
    fn drop(&mut self) {
        unsafe { UnregisterEventHotKey(self.0) };
    }
}
