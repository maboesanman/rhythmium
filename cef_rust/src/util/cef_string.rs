use std::{borrow::Borrow, marker::PhantomData, mem::ManuallyDrop};

use cef_wrapper::cef_capi_sys::{cef_string_userfree_t, cef_string_userfree_utf16_alloc, cef_string_userfree_utf16_free, cef_string_userfree_utf16_t, cef_string_utf16_t};
use widestring::{U16Str, U16String};

const HEADER_BYTES: usize = std::mem::size_of::<usize>();
const HEADER_LENGTH: usize = HEADER_BYTES >> 1;

/// The internal representation of a rust-originating cef_string_utf16_t.
///
/// This is a hack, because the destructor we pass to cef_string_utf16_t takes only a pointer to the data,
/// and therefore needs to store the length of data somewhere recoverable by the destructor.
/// we store it in the 8 bytes preceding the data, and set the str field of the cef_string_utf16_t to point to the data.
///
/// the destructor then recovers the length by subtracting HEADER_LENGTH from the pointer it is given,
/// then casts to a Box<CefStr> and drops it.
#[repr(C)]
struct CefRustStr {
    // this is the length of the data, not the length of the header.
    length: usize,

    // this is the unsized u16 slice. because this is unsized, it must be the last field.
    data: widestring::U16Str,
}

impl From<&str> for Box<CefRustStr> {
    fn from(value: &str) -> Self {
        CefRustStr::from_u16_iter(value.encode_utf16())
    }
}

impl Borrow<widestring::U16Str> for CefRustStr {
    fn borrow(&self) -> &widestring::U16Str {
        widestring::U16Str::from_slice(&self.data)
    }
}

impl From<&[u16]> for Box<CefRustStr> {
    fn from(value: &[u16]) -> Self {
        let mut all_data = Vec::<u16>::with_capacity(value.len() + HEADER_LENGTH);
        all_data[HEADER_LENGTH..].copy_from_slice(value);
        let all_data = core::ptr::from_mut(all_data.as_mut_slice());

        CefRustStr::from_data_without_length(all_data)
    }
}

impl From<Box<CefRustStr>> for cef_string_utf16_t {
    fn from(val: Box<CefRustStr>) -> Self {
        let mut manually_drop = ManuallyDrop::new(val);

        cef_string_utf16_t {
            str_: manually_drop.data.as_mut_ptr(),
            length: manually_drop.length,
            dtor: Some(CefRustStr::drop_string),
        }
    }
}



impl CefRustStr {
    /// #SAFETY
    /// data may be considered aligned to usize since it comes from the rust type,
    /// and we always create it to be aligned to usize.
    /// if the string comes from cef internally, it will have a different drop impl that
    /// will respect the semantics that were used to construct that string.
    unsafe extern "C" fn drop_string(ptr: *mut u16) {
        unsafe {
            let ptr = CefRustStr::from_data_raw(ptr);
            let _ = Box::from_raw(ptr);
        }
    }

    unsafe fn from_data_raw(data: *mut u16) -> *mut Self {
        let start_ptr = unsafe { data.byte_sub(HEADER_BYTES) };
        let length = unsafe { start_ptr.cast::<usize>().read_unaligned() };

        std::ptr::from_raw_parts_mut::<Self>(start_ptr, length + HEADER_LENGTH)
    }

    pub fn from_u16_iter(value: impl IntoIterator<Item = u16>) -> Box<Self> {
        let header_data = (0..HEADER_LENGTH).map(|_| 0);
        let all_data = Box::into_raw(header_data.chain(value).collect());
        Self::from_data_without_length(all_data)
    }

    fn from_data_without_length(data: *mut [u16]) -> Box<Self> {
        let (start_ptr, length) = data.to_raw_parts();

        unsafe {
            start_ptr
                .cast::<usize>()
                .write_unaligned(length - HEADER_LENGTH)
        };

        let cef_str_ptr = std::ptr::from_raw_parts_mut::<CefRustStr>(start_ptr, length);

        unsafe { Box::from_raw(cef_str_ptr) }
    }
}

pub fn str_into_cef_string_utf16(string: &str) -> cef_string_utf16_t {
    Box::<CefRustStr>::from(string).into()
}

/// # Safety
///
/// `cef_string` must be a valid pointer, and must not be dropped by anything else.
pub unsafe fn cef_string_userfree_into_string(cef_string: cef_string_userfree_t) -> Option<String> {
    if cef_string.is_null() {
        return None;
    }
    let boxed = unsafe { Box::from_raw(cef_string) };
    if boxed.str_.is_null() {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(boxed.str_, boxed.length) };

    let value = String::from_utf16_lossy(bytes);

    unsafe { boxed.dtor.unwrap()(boxed.str_) };

    Some(value)
}

/// # Safety
///
/// `cef_string` must be a valid pointer to a `cef_string_userfree_t`, and must live until the end of this function.
pub unsafe fn cef_string_utf16_into_string(
    cef_string: *const cef_string_utf16_t,
) -> Option<String> {
    let cef_string = unsafe { cef_string.as_ref() }?;
    let bytes = unsafe { std::slice::from_raw_parts(cef_string.str_, cef_string.length) };

    let value = String::from_utf16_lossy(bytes);

    Some(value)
}


#[repr(transparent)]
pub struct CefString(cef_string_utf16_t);

#[repr(transparent)]
pub struct CefOwnedString(cef_string_userfree_utf16_t);

impl Default for CefOwnedString {
    fn default() -> Self {
        Self(unsafe { cef_string_userfree_utf16_alloc() })
    }
}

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

const EMPTY_UTF16:cef_string_utf16_t  = cef_string_utf16_t {
    str_: std::ptr::null_mut(),
    length: 0,
    dtor: None,
};

fn cef_string_utf16_arg(arg: &U16Str) -> cef_string_utf16_t {
    if arg.is_empty() {
        return EMPTY_UTF16;
    }

    cef_string_utf16_t {
        str_: arg.as_ptr().cast_mut(),
        length: arg.len(),
        dtor: None,
    }
}

// #[cfg(test)]
// fn assert_cef_string_equals_str(rust_string: &str, cef_string: &cef_string_utf16_t) {
//     let rust_utf16_iter = rust_string.encode_utf16();

//     assert_eq!(rust_string.len(), cef_string.length);

//     let mut cef_string_ptr: *const u16 = cef_string.str_;
//     for c in rust_utf16_iter {
//         let corresponding = unsafe { *cef_string_ptr };
//         assert_eq!(c, corresponding);

//         unsafe { cef_string_ptr = cef_string_ptr.add(1) };
//     }
// }

// #[test]
// fn test_hello_world() {
//     let string = "hello world";
//     let cef_string = str_into_cef_string_utf16(string);
//     assert_cef_string_equals_str(&string, &cef_string);
//     let string = unsafe { cef_string_utf16_into_string(&cef_string) };
//     assert_eq!(string, Some("hello world".to_string()));
// }

// #[test]
// fn test_another_test_wohoooo() {
//     let string = "another_test_wohoooo";
//     let cef_string = str_into_cef_string_utf16(string);
//     assert_cef_string_equals_str(&string, &cef_string);
//     let string = unsafe { cef_string_utf16_into_string(&cef_string) };
//     assert_eq!(string, Some("another_test_wohoooo".to_string()));
// }

// #[test]
// fn test_empty() {
//     let string = "";
//     let cef_string = str_into_cef_string_utf16(string);
//     assert_cef_string_equals_str(&string, &cef_string);
//     let string = unsafe { cef_string_utf16_into_string(&cef_string) };
//     assert_eq!(string, Some("".to_string()));
// }
