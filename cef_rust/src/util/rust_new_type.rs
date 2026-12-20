#[allow(unused)]
pub(crate) unsafe trait RustNewType {
    type CefInternal;
}

#[allow(unused)]
pub(crate) unsafe trait CefInternal {
    type RustNewType;
}

macro_rules! cef_refcounted_newtype {
    ($rust:ident, $cef:ident) => {
        #[repr(transparent)]
        pub struct $rust(pub(crate) $cef);

        unsafe impl crate::util::rust_new_type::RustNewType for $rust {
            type CefInternal = $cef;
        }

        unsafe impl crate::util::rust_new_type::CefInternal for $cef {
            type RustNewType = $rust;
        }

        unsafe impl crate::util::starts_with::StartsWith<$cef> for $rust {}
        unsafe impl crate::util::starts_with::StartsWith<cef_sys::cef_capi_sys::cef_base_ref_counted_t> for $rust {}
        unsafe impl crate::util::starts_with::StartsWith<cef_sys::cef_capi_sys::cef_base_ref_counted_t> for $cef {}
    };
}

pub(crate) use cef_refcounted_newtype;