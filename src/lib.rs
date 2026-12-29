use std::ffi::c_void;

// Android calls this static native method through JNI. Neither JNI handle
// is needed for this probe, and neither is dereferenced.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_cloudcante_wolke_MainActivity_nativeProbe(
    _env: *mut c_void,
    _class: *mut c_void,
) -> i32 {
    42
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_probe_returns_expected_value() {
        assert_eq!(
            super::Java_com_cloudcante_wolke_MainActivity_nativeProbe(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ),
            42
        );
    }
}
