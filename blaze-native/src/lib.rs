//! BLAZE native performance core.
//!
//! This crate currently provides reusable Rust primitives. It is not yet loaded by
//! the Android app; JNI/Gradle wiring must be added and tested before its optimizations
//! affect Minecraft gameplay.

mod cache;
mod scheduler;
mod texture;

pub use cache::{verify_files, FileToVerify, VerificationResult};
pub use scheduler::{recommended_worker_count, WorkScheduler};
pub use texture::{generate_mipmaps, inspect_texture, resize_nearest, TextureInfo};

use std::ffi::c_char;

/// ABI smoke-test symbol for a future Android/JNI bridge.
#[no_mangle]
pub extern "C" fn blaze_engine_version() -> u32 {
    1
}

/// Returns a conservative worker count for launcher-side background work.
#[no_mangle]
pub extern "C" fn blaze_recommended_worker_count() -> u32 {
    recommended_worker_count() as u32
}

/// Verifies a file against a 40-character Minecraft SHA-1 hex digest.
///
/// Returns 1 for a match, 0 for mismatch or invalid input.
/// The caller must pass valid, NUL-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn blaze_verify_sha1(path: *const c_char, expected: *const c_char) -> i32 {
    if path.is_null() || expected.is_null() {
        return 0;
    }
    let path = match std::ffi::CStr::from_ptr(path).to_str() {
        Ok(value) => value,
        Err(_) => return 0,
    };
    let expected = match std::ffi::CStr::from_ptr(expected).to_str() {
        Ok(value) => value,
        Err(_) => return 0,
    };
    i32::from(cache::verify_one(std::path::Path::new(path), expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_count_is_bounded() {
        let count = recommended_worker_count();
        assert!((1..=4).contains(&count));
    }

    #[test]
    fn engine_exports_version() {
        assert_eq!(blaze_engine_version(), 1);
    }
}
