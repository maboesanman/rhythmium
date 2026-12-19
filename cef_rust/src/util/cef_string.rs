use cef_sys::cef_capi_sys::{cef_string_userfree_utf16_free, cef_string_userfree_utf16_t, cef_string_utf16_t};
use widestring::{U16Str};

#[repr(transparent)]
pub struct CefOwnedString(pub(crate) cef_string_userfree_utf16_t);

impl Drop for CefOwnedString {
    fn drop(&mut self) {
        unsafe { cef_string_userfree_utf16_free(self.0); }
    }
}

impl std::ops::Deref for CefOwnedString {
    type Target = CefString;

    fn deref(&self) -> &Self::Target {
        let ptr: *mut cef_string_utf16_t = self.0;
        let ptr: *mut CefString = ptr.cast();
        unsafe { ptr.as_ref_unchecked() }
    }
}

#[repr(transparent)]
pub struct CefString(cef_string_utf16_t);

impl std::ops::Deref for CefString {
    type Target = U16Str;

    fn deref(&self) -> &Self::Target {
        unsafe { U16Str::from_ptr(self.0.str_, self.0.length) }
    }
}

impl From<cef_string_userfree_utf16_t> for CefOwnedString {
    fn from(value: cef_string_userfree_utf16_t) -> Self {
        CefOwnedString(value)
    }
}

impl CefString {
    pub(crate) const EMPTY: cef_string_utf16_t  = cef_string_utf16_t {
        str_: std::ptr::null_mut(),
        length: 0,
        dtor: None,
    };
}


pub(crate) fn borrowed_cef_string_utf16_t(value: &U16Str) -> cef_string_utf16_t {
    if value.is_empty() {
        return CefString::EMPTY;
    }

    cef_string_utf16_t {
        str_: value.as_ptr().cast_mut(),
        length: value.len(),
        dtor: None,
    }
}
