//! 🎲️ Random bytes from the operating system: `/dev/urandom` on unix, `BCryptGenRandom` on windows (untested on this host).

/// 🎲️ Fills a buffer with bytes of the system generator; `None` when the system refuses.
pub fn fill(buffer: &mut [u8]) -> Option<()> { system(buffer) }

#[cfg(unix)]
fn system(buffer: &mut [u8]) -> Option<()> {
    use std::io::Read;
    std::fs::File::open("/dev/urandom").ok()?.read_exact(buffer).ok()
}

#[cfg(windows)]
fn system(buffer: &mut [u8]) -> Option<()> {
    #[link(name = "bcrypt")]
    extern "system" { fn BCryptGenRandom(algorithm: *mut core::ffi::c_void, buffer: *mut u8, count: u32, flags: u32) -> i32; }
    // SAFETY: the buffer is valid for `count` bytes; flag 2 (BCRYPT_USE_SYSTEM_PREFERRED_RNG) takes no algorithm handle.
    let status = unsafe { BCryptGenRandom(core::ptr::null_mut(), buffer.as_mut_ptr(), u32::try_from(buffer.len()).ok()?, 2) };
    (status >= 0).then_some(())
}

#[cfg(not(any(unix, windows)))]
fn system(_buffer: &mut [u8]) -> Option<()> { None }
