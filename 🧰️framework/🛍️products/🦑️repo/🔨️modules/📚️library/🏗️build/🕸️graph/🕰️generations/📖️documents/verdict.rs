//! 🧾️ Remembers on this machine that a content-addressed manifest passed the compiled generation schema and admission rules, so the next read parses it without validating it again.

use semio_framework_hash::sha256_hex;
use std::path::{Path, PathBuf};

const REVISION: &str = "manifest-verdict-v1";
const RETAINED: usize = 16;

fn directory() -> Option<PathBuf> {
    let path = |name| std::env::var_os(name).map(PathBuf::from);
    let home = std::env::home_dir;
    let base = if cfg!(target_os = "macos") {
        home()?.join("Library").join("Caches")
    } else if cfg!(windows) {
        path("LOCALAPPDATA").or_else(|| Some(home()?.join("AppData").join("Local")))?
    } else {
        path("XDG_CACHE_HOME").filter(|directory| directory.is_absolute()).or_else(|| Some(home()?.join(".cache")))?
    };
    base.is_absolute().then(|| base.join("semio").join("graph-manifest-verdicts"))
}

/// 🔑️ The verdict file of one manifest digest under the compiled schema and rules.
pub(super) fn path(digest: &str) -> Option<PathBuf> {
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) { return None; }
    let law = sha256_hex(format!("{REVISION}\n{}", super::SCHEMA["sha256"].as_str()?).as_bytes());
    Some(directory()?.join(format!("{}-{digest}", &law[..16])))
}

/// ✅️ Whether a previous full validation of exactly this manifest is on record.
pub(super) fn holds(path: &Path) -> bool { std::fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() == 0) }

/// 📝️ Records a successful validation and forgets all but the newest verdicts.
pub(super) fn record(path: &Path) {
    let Some(directory) = path.parent() else { return; };
    if std::fs::create_dir_all(directory).is_err() { return; }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&temporary, b"").and_then(|_| std::fs::rename(&temporary, path)).is_err() {
        let _ = std::fs::remove_file(&temporary);
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else { return; };
    let mut rows: Vec<_> = entries.filter_map(Result::ok).filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path()))).collect();
    rows.sort();
    let excess = rows.len().saturating_sub(RETAINED);
    for (_, old) in rows.into_iter().take(excess) { let _ = std::fs::remove_file(old); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_names_bind_the_digest_and_refuse_foreign_names() {
        let digest = "a".repeat(64);
        let name = path(&digest).unwrap();
        assert!(name.file_name().unwrap().to_str().unwrap().ends_with(&digest));
        assert!(path("../x").is_none() && path(&"g".repeat(64)).is_none());
    }

    #[test]
    fn a_recorded_verdict_holds_and_an_absent_one_does_not() {
        let directory = std::env::temp_dir().join(format!("semio-verdict-{}", std::process::id()));
        let file = directory.join("law-digest");
        assert!(!holds(&file));
        record(&file);
        assert!(holds(&file));
        std::fs::remove_dir_all(&directory).unwrap();
    }
}
