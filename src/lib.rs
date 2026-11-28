use std::ffi::{CString};

/// Returns a formatted float as a pointer to a C string.
/// 
/// <https://github.com/rust-lang/rust/tree/main/library/core/src/num/imp/flt2dec>
#[unsafe(no_mangle)]
pub extern "C" fn pretty_float(float_value: f32) -> *mut i8 {
    let result = CString::new(format!("{}", float_value)).unwrap();
    result.into_raw()
}
