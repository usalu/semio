//! 🌡️ Owns the initial warm OS MCP response during workspace launcher handoff.

use serde_json::{json, Value};
use std::sync::LazyLock;

const SOURCE: &str = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧬️schema/🔣️.json";

const CONTRACT: &[u8] = include_bytes!("🧬️schema/🔣️.json");

const INSTRUCTIONS: &str = include_str!("../../🧭️protocol/🧬️schema/📜️instructions.json");
const VERSIONS: &str = include_str!("../../🧭️protocol/🧬️schema/🗓️versions.json");

static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let contract: Value = serde_json::from_slice(CONTRACT).expect("OS MCP gateway contract");
    contract["definitions"]["NativePrelude"]["const"].clone()
});
static VERSIONS_SUPPORTED: LazyLock<Vec<String>> = LazyLock::new(|| serde_json::from_str(VERSIONS).expect("OS MCP versions"));
static WARM_INSTRUCTIONS: LazyLock<String> = LazyLock::new(|| {
    let text: String = serde_json::from_str(INSTRUCTIONS).expect("OS MCP instructions");
    format!("{text}\n{}", POLICY["instructionsSuffix"].as_str().expect("warm instructions"))
});

/// 🪪️ Names the exact authored materials that determine a warming response.
pub const MATERIALS: [(&str, &[u8]); 3] = [
    (SOURCE, CONTRACT),
    ("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️protocol/🧬️schema/📜️instructions.json", INSTRUCTIONS.as_bytes()),
    ("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️protocol/🧬️schema/🗓️versions.json", VERSIONS.as_bytes()),
];

/// 🏷️ Checks the workspace entry that owns the receiving protocol.
pub fn selects(script: &str, args: &[String]) -> bool {
    POLICY["workspaceScript"] == script && POLICY["arguments"].as_array().is_some_and(|words|
        args.len() == words.len() && args.iter().zip(words).all(|(asked, word)| word == asked.as_str()))
}

/// ✅ Checks the existing explicit executable override before replying outside the OS owner.
#[cfg(unix)]
pub fn executable_override(path: &std::path::Path) -> bool {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    unsafe extern "C" { fn access(path: *const std::ffi::c_char, mode: i32) -> i32; }
    const X_OK: i32 = 1;
    let Ok(name) = CString::new(path.as_os_str().as_bytes()) else { return false; };
    std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file()) && unsafe { access(name.as_ptr(), X_OK) == 0 }
}

/// 🧮️ Limits the bytes held across the inherited handoff.
pub fn maximum_bytes() -> usize {
    POLICY["maximumBytes"].as_u64().expect("OS MCP warm byte ceiling") as usize
}

/// 🔗️ Names the locator of the private transferred prefix stream.
pub fn environment() -> &'static str {
    POLICY["environment"].as_str().expect("OS MCP warm transport environment")
}

/// 📤️ Answers one complete eligible first frame while retaining the entire input sample for its owner.
pub fn reply(sample: &[u8]) -> Option<Vec<u8>> {
    if sample.len() > maximum_bytes() { return None; }
    let end = sample.iter().position(|byte| *byte == b'\n')?;
    let line = &sample[..end];
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if line.contains(&b'\r') { return None; }
    let request: Value = serde_json::from_slice(line).ok()?;
    if request["jsonrpc"] != "2.0" || request["method"] != "initialize" { return None; }
    let id = &request["id"];
    if !(id.is_string() || id.as_i64().is_some_and(|value| value.unsigned_abs() <= 9_007_199_254_740_991)) {
        return None;
    }
    let versions = &*VERSIONS_SUPPORTED;
    let version = request["params"]["protocolVersion"].as_str().filter(|requested| versions.iter().any(|known| known == requested))
        .unwrap_or(&versions[0]);
    let response = json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": {
            "protocolVersion": version,
            "capabilities": {
                "tools": { "listChanged": true },
                "resources": { "listChanged": true, "subscribe": true },
                "prompts": { "listChanged": true }
            },
            "serverInfo": &POLICY["server"],
            "instructions": &*WARM_INSTRUCTIONS,
        }
    });
    let mut bytes = serde_json::to_vec(&response).ok()?;
    bytes.push(b'\n');
    (bytes.len() <= maximum_bytes()).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_response_follows_the_neutral_os_session_vectors() {
        let suite: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let fallback = suite["replies"][0]["reply"]["result"].clone();
        for row in suite["nativePrelude"].as_array().unwrap() {
            let input: String = row["lines"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
            let received = reply(input.as_bytes()).map(|bytes| serde_json::from_slice::<Value>(&bytes).unwrap()).unwrap_or_default();
            if row["answer"].is_null() {
                assert!(received.is_null(), "{}", row["name"]);
            } else {
                let mut expected = fallback.clone();
                expected["protocolVersion"] = row["answer"]["protocolVersion"].clone();
                assert_eq!(received, json!({"jsonrpc":"2.0","id":row["answer"]["id"],"result":expected}), "{}", row["name"]);
            }
        }
        let mut too_large = suite["nativePrelude"][0]["lines"][0].as_str().unwrap().as_bytes().to_vec();
        too_large.resize(maximum_bytes()+1, b' ');
        assert!(reply(&too_large).is_none());
    }
}
