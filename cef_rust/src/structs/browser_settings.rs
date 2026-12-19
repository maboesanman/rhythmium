use cef_sys::cef_capi_sys::cef_browser_settings_t;
use widestring::U16Str;

use crate::util::wrap::{wrap_arg_optional_bool, wrap_arg_optional_str};

#[derive(Default)]
pub struct BrowserSettings<'a> {
    pub windowless_frame_rate: Option<u32>,

    pub standard_font_family: Option<&'a U16Str>,
    pub fixed_font_family: Option<&'a U16Str>,
    pub serif_font_family: Option<&'a U16Str>,
    pub sans_serif_font_family: Option<&'a U16Str>,
    pub cursive_font_family: Option<&'a U16Str>,
    pub fantasy_font_family: Option<&'a U16Str>,
    pub default_font_size: Option<u32>,
    pub default_fixed_font_size: Option<u32>,
    pub minimum_font_size: Option<u32>,
    pub minimum_logical_font_size: Option<u32>,

    pub default_encoding: Option<&'a U16Str>,
    pub remote_fonts: Option<bool>,
    pub javascript: Option<bool>,
    pub javascript_close_windows: Option<bool>,
    pub javascript_access_clipboard: Option<bool>,
    pub javascript_dom_paste: Option<bool>,
    pub image_loading: Option<bool>,
    pub image_shrink_standalone_to_fit: Option<bool>,
    pub text_area_resize: Option<bool>,
    pub tab_to_links: Option<bool>,
    pub local_storage: Option<bool>,
    pub databases: Option<bool>,
    pub webgl: Option<bool>,
    pub background_color: u32,
    pub chrome_status_bubble: Option<bool>,
    pub chrome_zoom_bubble: Option<bool>,
}

impl<'a> From<BrowserSettings<'a>> for cef_browser_settings_t {
    fn from(value: BrowserSettings) -> Self {
        cef_browser_settings_t {
            size: std::mem::size_of::<cef_browser_settings_t>(),
            windowless_frame_rate: value.windowless_frame_rate.unwrap_or(0) as i32,
            standard_font_family: wrap_arg_optional_str(value.standard_font_family),
            fixed_font_family: wrap_arg_optional_str(value.fixed_font_family),
            serif_font_family: wrap_arg_optional_str(value.serif_font_family),
            sans_serif_font_family: wrap_arg_optional_str(value.sans_serif_font_family),
            cursive_font_family: wrap_arg_optional_str(value.cursive_font_family),
            fantasy_font_family: wrap_arg_optional_str(value.fantasy_font_family),
            default_font_size: value.default_font_size.unwrap_or(0) as i32,
            default_fixed_font_size: value.default_fixed_font_size.unwrap_or(0) as i32,
            minimum_font_size: value.minimum_font_size.unwrap_or(0) as i32,
            minimum_logical_font_size: value.minimum_logical_font_size.unwrap_or(0) as i32,
            default_encoding: wrap_arg_optional_str(value.default_encoding),
            remote_fonts: wrap_arg_optional_bool(value.remote_fonts),
            javascript: wrap_arg_optional_bool(value.javascript),
            javascript_close_windows: wrap_arg_optional_bool(value.javascript_close_windows),
            javascript_access_clipboard: wrap_arg_optional_bool(value.javascript_access_clipboard),
            javascript_dom_paste: wrap_arg_optional_bool(value.javascript_dom_paste),
            image_loading: wrap_arg_optional_bool(value.image_loading),
            image_shrink_standalone_to_fit: wrap_arg_optional_bool(value.image_shrink_standalone_to_fit),
            text_area_resize: wrap_arg_optional_bool(value.text_area_resize),
            tab_to_links: wrap_arg_optional_bool(value.tab_to_links),
            local_storage: wrap_arg_optional_bool(value.local_storage),
            databases_deprecated: wrap_arg_optional_bool(value.databases),
            webgl: wrap_arg_optional_bool(value.webgl),
            background_color: value.background_color,
            chrome_status_bubble: wrap_arg_optional_bool(value.chrome_status_bubble),
            chrome_zoom_bubble: wrap_arg_optional_bool(value.chrome_zoom_bubble),
        }
    }
}
