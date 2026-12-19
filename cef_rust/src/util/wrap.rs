
use cef_sys::cef_capi_sys::{cef_state_t, cef_string_t};
use widestring::U16Str;

use crate::util::cef_string::{CefOwnedString, CefString};


pub fn wrap_boolean(b: bool) -> i32 {
    if b { 1 } else { 0 }
}

pub fn wrap_arg_optional_bool(value: Option<bool>) -> cef_state_t {
    match value {
        Some(true) => cef_sys::cef_capi_sys::cef_state_t_STATE_ENABLED,
        Some(false) => cef_sys::cef_capi_sys::cef_state_t_STATE_DISABLED,
        None => cef_sys::cef_capi_sys::cef_state_t_STATE_DEFAULT,
    }
}

pub fn wrap_arg_str(value: &U16Str) -> cef_string_t {
    super::cef_string::borrowed_cef_string_utf16_t(value)
}

pub fn wrap_arg_optional_str(value: Option<&U16Str>) -> cef_string_t {
    match value {
        Some(value) => wrap_arg_str(value),
        None => CefString::EMPTY,
    }
}

pub fn wrap_callback_arg_str<'a>(value: *const cef_string_t) -> Option<&'a U16Str> {
    let value: *const CefString = value.cast();
    let value = unsafe { value.as_ref() };
    value.map(|x| x.as_ref())
}

// pub fn wrap_arg_optional_path()

pub fn wrap_ret_string(value: cef_sys::cef_capi_sys::cef_string_userfree_t) -> Option<CefOwnedString> {
    if value.is_null() {
        None
    } else {
        Some(CefOwnedString(value))
    }
}
