//! 📏️ Tracked-path budget measured like real checkouts enforce it: UTF-16 code units for the whole repository-relative path and UTF-8
//! bytes per component. Both limits live in `collisionPolicy` of the taxonomy.
//! @see 🟦️.ts

use serde_json::Value;

/// 💰️ The violated budget codes of a repository-relative path: `path-too-long` and `path-component-too-long`.
pub fn path_budget_codes(path: &str, policy: &Value) -> Vec<&'static str> {
    let mut codes = Vec::new();
    if path.encode_utf16().count() as f64 > policy["maxPathUtf16Units"].as_f64().unwrap_or(f64::NAN) { codes.push("path-too-long"); }
    let longest = path.replace('\\', "/").split('/').map(str::len).max().unwrap_or(0);
    if longest as f64 > policy["maxComponentUtf8Bytes"].as_f64().unwrap_or(f64::NAN) { codes.push("path-component-too-long"); }
    codes
}
