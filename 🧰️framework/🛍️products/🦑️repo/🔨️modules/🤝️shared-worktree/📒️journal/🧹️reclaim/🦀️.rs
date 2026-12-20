//! 🧹️ Reclaims staging files that a crash left in `<store>/v1/tmp`, twin of `reclaimStagingV1`: with an origin its own leftovers go at once (names `<origin>-<pid>-<start>-<16 hex>` whose process is dead); with an age every file whose newest timestamp is older goes, `.nfs*` placeholders and displaced origin files stay. A store without `tmp` yields nothing and is never created.
//! @see ../🟦️.ts

use super::store::store_paths;
use semio_framework_process_identity::{process_is_absent, process_start};
use std::{fs, path::Path, time::UNIX_EPOCH};

/// 🧹️ How many files and bytes were removed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reclaimed { pub files: u64, pub bytes: u64 }

fn alive(pid: u64, start: u64) -> bool {
    if start == 0 { return true; }
    if process_is_absent(pid) { return false; }
    process_start(pid).is_none_or(|seen| seen.abs_diff(start) <= 3000)
}

fn owned_by(name: &str, origin: &str) -> Option<(u64, u64)> {
    let rest = name.strip_prefix(origin)?.strip_prefix('-')?;
    let mut parts = rest.split('-');
    let (pid, start, token) = (parts.next()?, parts.next()?, parts.next()?);
    let number = |text: &str| if text.bytes().all(|byte| byte.is_ascii_digit()) { text.parse().ok() } else { None };
    if parts.next().is_some() || token.len() != 16 || !token.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) { return None; }
    Some((number(pid)?, number(start)?))
}

fn newest_ms(info: &fs::Metadata) -> f64 {
    let ms = |time: std::io::Result<std::time::SystemTime>| time.ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |span| span.as_secs_f64() * 1000.0);
    let modified = ms(info.modified());
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; modified.max(info.ctime() as f64 * 1000.0 + info.ctime_nsec() as f64 / 1e6) }
    #[cfg(not(unix))]
    { modified }
}

/// 🧹️ Reclaims the staging files of `store`; `now` is milliseconds since the epoch.
pub fn reclaim_staging(store: &Path, origin: Option<&str>, older_than_ms: Option<u64>, now: u64) -> Reclaimed {
    let mut done = Reclaimed::default();
    let Ok(listing) = fs::read_dir(store_paths(store).tmp) else { return done; };
    for item in listing.filter_map(Result::ok) {
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with(".nfs") || name.ends_with("-displaced") || name.ends_with(".displaced") { continue; }
        let Ok(info) = fs::symlink_metadata(item.path()) else { continue; };
        if !info.is_file() { continue; }
        let dead = origin.and_then(|origin| owned_by(&name, origin)).is_some_and(|(pid, start)| !alive(pid, start));
        let old = older_than_ms.is_some_and(|limit| now as f64 - newest_ms(&info) > limit as f64);
        if (dead || old) && fs::remove_file(item.path()).is_ok() { done.files += 1; done.bytes += info.len(); }
    }
    done
}
