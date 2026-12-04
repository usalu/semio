//! 📂️ Selects physical POSIX open flags for the host kernel ABI.

/// 📁️ Returns no-follow flags for opening a file or directory by descriptor.
pub(super) const fn physical_flags(directory: bool, nonblocking: bool) -> i32 {
    let (nofollow, dir, nonblock) = if cfg!(target_os = "macos") {
        (0x100, 0x100000, 4)
    } else if cfg!(any(target_arch = "aarch64", target_arch = "arm", target_arch = "powerpc", target_arch = "powerpc64")) {
        (0x8000, 0x4000, 0x800)
    } else if cfg!(any(target_arch = "mips", target_arch = "mips64")) {
        (0x20000, 0x10000, 0x80)
    } else if cfg!(target_arch = "sparc64") {
        (0x20000, 0x10000, 0x4000)
    } else {
        (0x20000, 0x10000, 0x800)
    };
    nofollow | if directory { dir } else { 0 } | if nonblocking { nonblock } else { 0 }
}
