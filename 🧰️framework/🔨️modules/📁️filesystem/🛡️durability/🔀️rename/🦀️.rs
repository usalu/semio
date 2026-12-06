//! 🔀️ Accesses the Linux kernel's directory-relative atomic rename operations.

use std::ffi::{c_int, c_long, c_uint, CStr};

/// 🗃️ Applies the Linux UAPI rename flags to two directory-relative paths.
pub(crate) fn rename_at(from_dir: c_int, from: &CStr, to_dir: c_int, to: &CStr, flags: c_uint) -> c_int {
    #[cfg(any(target_arch = "aarch64", all(target_arch = "x86_64", target_pointer_width = "64")))]
    {
        #[cfg(target_arch = "aarch64")]
        const SYS_RENAMEAT2: c_long = 276;
        #[cfg(target_arch = "x86_64")]
        const SYS_RENAMEAT2: c_long = 316;
        unsafe extern "C" { fn syscall(number: c_long, ...) -> c_long; }
        unsafe { syscall(SYS_RENAMEAT2, from_dir, from.as_ptr(), to_dir, to.as_ptr(), flags) as c_int }
    }
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", target_pointer_width = "64"))))]
    {
        use std::ffi::c_char;
        unsafe extern "C" { fn renameat2(from_dir: c_int, from: *const c_char, to_dir: c_int, to: *const c_char, flags: c_uint) -> c_int; }
        unsafe { renameat2(from_dir, from.as_ptr(), to_dir, to.as_ptr(), flags) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
