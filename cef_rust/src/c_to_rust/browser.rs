use cef_sys::cef_capi_sys::cef_browser_t;

use crate::util::{cef_arc::CefArc, rust_new_type::cef_refcounted_newtype};

use super::browser_host::BrowserHost;

cef_refcounted_newtype!(Browser, cef_browser_t);

impl Browser {
    pub fn get_host(&self) -> CefArc<BrowserHost> {
        let ptr = &self.0 as *const _ as *mut _;
        unsafe {
            let host_t = self.0.get_host.unwrap()(ptr);
            CefArc::from_raw(host_t.cast())
        }
    }
}
