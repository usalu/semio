//! 🔓️ Raises the soft open file limit of the process to the policy target so that every child inherits it.
//! A job of launchd starts with the soft limit 256, which breaks tests and builds with `EMFILE`; raising the soft
//! limit needs no privilege as long as it stays below the hard limit and `kern.maxfilesperproc`.
//!
//! @see https://man7.org/linux/man-pages/man2/getrlimit.2.html
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🔓️open-files/🔣️policy.json

/// 🎯️ The soft limit to request: never lower than the current one, at most the hard limit, the per process cap and the target.
pub fn soft_target(soft: u64, hard: u64, max_per_process: Option<u64>, target: u64) -> u64 {
    soft.max(hard.min(max_per_process.unwrap_or(u64::MAX)).min(target))
}

/// 📜️ The target of the policy.
pub fn policy_target() -> u64 {
    serde_json::from_str::<serde_json::Value>(include_str!("🔣️policy.json")).ok()
        .and_then(|policy| policy["targetSoft"].as_u64()).unwrap_or(65536)
}

/// 🔓️ Raises the soft limit best-effort and returns the limit in force afterwards, `None` where the platform has no such limit.
pub fn raise() -> Option<u64> {
    platform::raise(policy_target())
}

#[cfg(unix)]
mod platform {
    use std::ffi::{c_char, c_int, c_void};

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Limit { pub soft: u64, pub hard: u64 }

    #[cfg(target_os = "macos")]
    const NOFILE: c_int = 8;
    #[cfg(not(target_os = "macos"))]
    const NOFILE: c_int = 7;
    #[cfg(target_os = "macos")]
    const INFINITY: u64 = (1 << 63) - 1;
    #[cfg(not(target_os = "macos"))]
    const INFINITY: u64 = u64::MAX;

    unsafe extern "C" {
        fn getrlimit(resource: c_int, limit: *mut Limit) -> c_int;
        fn setrlimit(resource: c_int, limit: *const Limit) -> c_int;
        #[cfg(target_os = "macos")]
        fn sysctlbyname(name: *const c_char, old: *mut c_void, old_len: *mut usize, new: *const c_void, new_len: usize) -> c_int;
    }

    #[cfg(target_os = "macos")]
    fn max_per_process() -> Option<u64> {
        let mut value: i32 = 0;
        let mut length = size_of::<i32>();
        let status = unsafe { sysctlbyname(c"kern.maxfilesperproc".as_ptr() as *const c_char, &mut value as *mut i32 as *mut c_void, &mut length, std::ptr::null(), 0) };
        (status == 0 && value > 0).then_some(value as u64)
    }

    #[cfg(not(target_os = "macos"))]
    fn max_per_process() -> Option<u64> { None }

    pub fn raise(target: u64) -> Option<u64> {
        let mut limit = Limit { soft: 0, hard: 0 };
        if unsafe { getrlimit(NOFILE, &mut limit) } != 0 { return None; }
        if limit.soft == INFINITY { return Some(limit.soft); }
        let wanted = super::soft_target(limit.soft, limit.hard, max_per_process(), target);
        if wanted > limit.soft {
            let raised = Limit { soft: wanted, hard: limit.hard };
            if unsafe { setrlimit(NOFILE, &raised) } == 0 { return Some(wanted); }
        }
        Some(limit.soft)
    }
}

#[cfg(not(unix))]
mod platform {
    pub fn raise(_target: u64) -> Option<u64> { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(value: &serde_json::Value) -> u64 {
        value.as_str().map_or_else(|| value.as_u64().unwrap(), |_| u64::MAX)
    }

    #[test]
    fn soft_target_matches_the_language_agnostic_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️vectors.json")).unwrap();
        for vector in vectors["vectors"].as_array().unwrap() {
            let got = soft_target(number(&vector["soft"]), number(&vector["hard"]), vector["maxPerProcess"].as_u64(), vector["target"].as_u64().unwrap());
            assert_eq!(got, number(&vector["expected"]), "{}", vector["name"]);
        }
    }

    #[test]
    fn raise_never_lowers_the_limit() {
        #[cfg(unix)]
        assert!(raise().unwrap() >= 256.min(policy_target()));
    }
}
