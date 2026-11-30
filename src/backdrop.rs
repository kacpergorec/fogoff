//! Skala szarości tła nakładki przez prywatne warstwy Core Animation
//! (`CABackdropLayer` + filtr `colorSaturate`). Brak klas = funkcja niedostępna.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{msg_send, MainThreadMarker};
use objc2_app_kit::NSView;
use objc2_foundation::{NSArray, NSNumber, NSString};

pub struct Backdrop {
    layer: Retained<AnyObject>,
}

fn set_value(object: &AnyObject, value: &AnyObject, key: &str) {
    unsafe {
        let _: () = msg_send![object, setValue: value, forKey: &*NSString::from_str(key)];
    }
}

impl Backdrop {
    pub fn available() -> bool {
        AnyClass::get(c"CABackdropLayer").is_some() && AnyClass::get(c"CAFilter").is_some()
    }

    /// `amount`: 1 = kolory bez zmian, 0 = szare.
    fn filter(amount: f64) -> Option<Retained<AnyObject>> {
        let class = AnyClass::get(c"CAFilter")?;
        unsafe {
            let filter: Option<Retained<AnyObject>> =
                msg_send![class, filterWithType: &*NSString::from_str("colorSaturate")];
            let filter = filter?;
            set_value(&filter, &NSNumber::new_f64(amount.clamp(0.0, 1.0)), "inputAmount");
            Some(filter)
        }
    }

    pub fn attach(view: &NSView, _mtm: MainThreadMarker) -> Option<Self> {
        let layer_class = AnyClass::get(c"CABackdropLayer")?;
        unsafe {
            view.setWantsLayer(true);
            let root: Retained<AnyObject> = msg_send![view, layer];
            let layer: Retained<AnyObject> = msg_send![layer_class, new];
            let filters = NSArray::from_retained_slice(&[Self::filter(1.0)?]);
            let _: () = msg_send![&*layer, setFilters: &*filters];
            set_value(&layer, &NSNumber::new_bool(true), "windowServerAware");
            set_value(&layer, &NSNumber::new_f64(1.0), "scale");
            let _: () = msg_send![&*layer, setFrame: view.bounds()];
            // Warstwa rośnie razem z oknem (kCALayerWidthSizable | kCALayerHeightSizable).
            let _: () = msg_send![&*layer, setAutoresizingMask: 18_u32];
            let _: () = msg_send![&*root, addSublayer: &*layer];
            let _: () = msg_send![&*layer, setHidden: true];
            Some(Self { layer })
        }
    }

    /// `gray` 0..1: 0 = kolory bez zmian, 1 = całkiem szare.
    pub fn set(&self, gray: f64) {
        unsafe {
            if let Some(transaction) = AnyClass::get(c"CATransaction") {
                let _: () = msg_send![transaction, begin];
                let _: () = msg_send![transaction, setDisableActions: true];
            }
            let _: () = msg_send![&*self.layer, setHidden: gray <= 0.0];
            // Zmiana parametru istniejącego filtra nie jest widoczna; świeży filtr tak.
            if let Some(filter) = Self::filter(1.0 - gray) {
                let filters = NSArray::from_retained_slice(&[filter]);
                let _: () = msg_send![&*self.layer, setFilters: &*filters];
            }
            if let Some(transaction) = AnyClass::get(c"CATransaction") {
                let _: () = msg_send![transaction, commit];
            }
        }
    }
}
