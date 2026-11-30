//! Cienka warstwa nad API C: lista okien i prywatny blur.

use std::ffi::{c_char, c_void};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString};

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> *mut c_void;
    fn CGDisplayVendorNumber(display: u32) -> u32;
    fn CGDisplayModelNumber(display: u32) -> u32;
    fn CGDisplaySerialNumber(display: u32) -> u32;
}

const ON_SCREEN_ONLY: u32 = 1;
const EXCLUDE_DESKTOP: u32 = 1 << 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowInfo {
    pub number: u32,
    pub pid: i32,
    pub layer: i64,
    pub alpha: f64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

type Dict = NSDictionary<NSString, AnyObject>;

fn number(dict: &Dict, key: &str) -> Option<Retained<NSNumber>> {
    dict.objectForKey(&NSString::from_str(key))?.downcast::<NSNumber>().ok()
}

/// Okna na ekranie, od przedniego do tylnego. Nie wymaga uprawnień.
pub fn window_list() -> Vec<WindowInfo> {
    let ptr = unsafe { CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0) };
    // CFArray jest mostkowany z NSArray; funkcja "Copy" oddaje własność.
    let Some(array) = (unsafe { Retained::from_raw(ptr.cast::<NSArray<Dict>>()) }) else {
        return Vec::new();
    };
    array
        .iter()
        .filter_map(|dict| {
            let bounds = dict
                .objectForKey(&NSString::from_str("kCGWindowBounds"))?
                .downcast::<NSDictionary>()
                .ok()?;
            // SAFETY: słownik granic ma klucze NSString.
            let bounds: Retained<Dict> = unsafe { Retained::cast_unchecked(bounds) };
            Some(WindowInfo {
                number: number(&dict, "kCGWindowNumber")?.unsignedIntValue(),
                pid: number(&dict, "kCGWindowOwnerPID")?.intValue(),
                layer: number(&dict, "kCGWindowLayer")?.longLongValue(),
                alpha: number(&dict, "kCGWindowAlpha")?.doubleValue(),
                x: number(&bounds, "X")?.doubleValue(),
                y: number(&bounds, "Y")?.doubleValue(),
                width: number(&bounds, "Width")?.doubleValue(),
                height: number(&bounds, "Height")?.doubleValue(),
            })
        })
        .collect()
}

/// Identyfikator monitora stały między restartami.
pub fn display_key(display: u32) -> String {
    unsafe {
        format!(
            "{}-{}-{}",
            CGDisplayVendorNumber(display),
            CGDisplayModelNumber(display),
            CGDisplaySerialNumber(display)
        )
    }
}

type ConnectionFn = unsafe extern "C" fn() -> i32;
type BlurFn = unsafe extern "C" fn(i32, i32, i32) -> i32;

fn symbol(name: &'static [u8]) -> Option<*mut c_void> {
    let ptr = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr().cast::<c_char>()) };
    (!ptr.is_null()).then_some(ptr)
}

/// Prywatne API: `None`, gdy system go nie ma.
#[derive(Clone, Copy)]
pub struct Blur {
    connection: ConnectionFn,
    set_radius: BlurFn,
}

impl Blur {
    pub fn load() -> Option<Self> {
        let connection = symbol(b"CGSMainConnectionID\0")?;
        let set_radius = symbol(b"CGSSetWindowBackgroundBlurRadius\0")?;
        // SAFETY: sygnatury zgodne z używanymi m.in. przez iTerm2 i Alacritty.
        unsafe {
            Some(Self {
                connection: std::mem::transmute::<*mut c_void, ConnectionFn>(connection),
                set_radius: std::mem::transmute::<*mut c_void, BlurFn>(set_radius),
            })
        }
    }

    pub fn set(&self, window_number: isize, radius: u32) -> bool {
        unsafe { (self.set_radius)((self.connection)(), window_number as i32, radius as i32) == 0 }
    }
}
