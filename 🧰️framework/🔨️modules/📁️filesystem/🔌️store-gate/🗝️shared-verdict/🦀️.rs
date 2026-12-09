//! 🗝️ Verdicts of the shared store that the processes of one machine hand to each other (ephemeral, local-only).

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ACCESS: [&str; 5] = ["ok", "missing", "denied", "waiting-for-consent", "stalled"];

/// ⏱️ How long a verdict of another process is adopted without probing again.
pub fn limit() -> Duration {
    Duration::from_millis(super::SCHEMA["definitions"]["Policy"]["const"]["sharedVerdictMilliseconds"].as_u64().expect("shared verdict limit"))
}

/// 🏷️ The verdict file name of one store: runs of characters other than letters and digits become one underscore, the last 120 characters are kept.
pub fn file_name(store: &str) -> String {
    let mut name = String::new();
    for character in store.chars() {
        if character.is_ascii_alphanumeric() { name.push(character); } else if !name.ends_with('_') { name.push('_'); }
    }
    let skip = name.chars().count().saturating_sub(120);
    format!("{}.json", name.chars().skip(skip).collect::<String>())
}

/// ⚖️ Adopts a known refusal (never `ok`: only the own probe of a process proves that it may open the store) younger than the limit and not from the future.
pub fn adoptable(access: &str, age_milliseconds: i64, limit: Duration) -> bool {
    access != "ok" && ACCESS.contains(&access) && age_milliseconds >= 0 && (age_milliseconds as u128) < limit.as_millis()
}

fn directory() -> PathBuf {
    std::env::var_os("SEMIO_STORE_VERDICT_DIRECTORY").map_or_else(|| std::env::temp_dir().join("semio-store-verdict"), PathBuf::from)
}

fn now_milliseconds() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as i64)
}

pub(super) fn read_in(directory: &Path, store: &str, now: i64) -> Option<&'static str> {
    let text = std::fs::read_to_string(directory.join(file_name(store))).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    if value["version"] != 1 || value["store"] != store { return None; }
    let (access, at) = (value["access"].as_str()?, value["atMs"].as_i64()?);
    adoptable(access, now - at, limit()).then(|| ACCESS.into_iter().find(|known| *known == access)).flatten()
}

pub(super) fn write_in(directory: &Path, store: &str, access: &str, now: i64) {
    let _ = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(directory)?;
        let file = directory.join(file_name(store));
        let staged = file.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&staged, json!({"version": 1, "store": store, "access": access, "atMs": now}).to_string())?;
        std::fs::rename(staged, file)
    })();
}

/// 📖️ The access another process of this machine saw a moment ago.
pub fn read(store: &Path) -> Option<&'static str> { read_in(&directory(), &store.to_string_lossy(), now_milliseconds()) }

/// 📝️ Hands the access this process saw to the other processes of this machine.
pub fn write(store: &Path, access: &str) { write_in(&directory(), &store.to_string_lossy(), access, now_milliseconds()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_verdict_matches_the_neutral_cases() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        assert_eq!(limit().as_millis() as u64, cases["sharedVerdictMilliseconds"].as_u64().unwrap());
        for row in cases["fileNames"].as_array().unwrap() {
            assert_eq!(file_name(row["store"].as_str().unwrap()), row["file"].as_str().unwrap());
        }
        for row in cases["adoption"].as_array().unwrap() {
            assert_eq!(adoptable(row["access"].as_str().unwrap(), row["ageMilliseconds"].as_i64().unwrap(), limit()), row["adopted"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn a_written_verdict_is_read_back_until_it_is_old() {
        let directory = std::env::temp_dir().join(format!("semio-verdict-test-{}", std::process::id()));
        write_in(&directory, "/store/x", "stalled", 1000);
        assert_eq!(read_in(&directory, "/store/x", 1000 + limit().as_millis() as i64 - 1), Some("stalled"));
        assert_eq!(read_in(&directory, "/store/x", 1000 + limit().as_millis() as i64), None);
        assert_eq!(read_in(&directory, "/store/y", 1000), None);
        let _ = std::fs::remove_dir_all(directory);
    }
}
