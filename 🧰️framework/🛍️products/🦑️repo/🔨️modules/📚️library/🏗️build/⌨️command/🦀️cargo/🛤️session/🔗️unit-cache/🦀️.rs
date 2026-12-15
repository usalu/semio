use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 🏁️ Where the verb of the unit cache lives, relative to the checkout.
pub const ENTRY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔗️native-chain/🏁️entry.ts";

/// 🔗️ What the native session tells the unit-cache chain about one launch; the field names are those of `NativeChainRequestV1`.
/// @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔗️native-chain/🟦️.ts
pub struct Chain<'a> {
    pub cache_root: &'a Path,
    pub lane: &'a str,
    pub lane_root: &'a Path,
    pub scheduler: &'a Path,
    pub compiler: &'a str,
    pub toolchain: &'a str,
    pub focus: &'a [String],
    pub slots: u64,
    pub workspace_root: &'a Path,
}

/// 🔗️ The request the verb of the unit cache answers the environment block for.
pub fn request(chain: &Chain) -> Value {
    json!({
        "cacheRoot": chain.cache_root.to_string_lossy(),
        "lane": chain.lane,
        "laneRoot": chain.lane_root.to_string_lossy(),
        "scheduler": chain.scheduler.to_string_lossy(),
        "compiler": chain.compiler,
        "toolchain": chain.toolchain,
        "focus": chain.focus,
        "slots": chain.slots,
        "workspaceRoot": chain.workspace_root.to_string_lossy(),
    })
}

/// 🔗️ The variables to put into the environment of Cargo, `None` when the answer is a refusal (`SEMIO_UNIT_CACHE=off`, no wrapper) or no object of strings: the session then keeps its scheduler wrapper and runs uncached.
pub fn variables(answer: &str) -> Option<Vec<(String, String)>> {
    let object = serde_json::from_str::<Value>(answer.trim()).ok()?;
    let object = object.as_object()?;
    let rows: Vec<(String, String)> = object.iter().map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned()))).collect::<Option<_>>()?;
    let refused = rows.iter().any(|(name, value)| name == "SEMIO_UNIT_CACHE" && value == "off") || rows.iter().all(|(name, _)| name != "RUSTC_WRAPPER");
    (!refused).then_some(rows)
}

/// 🔗️ Asks the entry of the unit cache for the block of this launch; `None` (uncached) when the runtime, the entry or the answer is missing.
pub fn block(chain: &Chain, entry: &Path) -> Option<Vec<(String, String)>> {
    let runtime = js_runtime::runtime(&|name| std::env::var(name).ok())?;
    let run = Command::new(runtime).arg(entry).arg(request(chain).to_string()).stdin(Stdio::null()).stderr(Stdio::inherit()).output().ok()?;
    run.status.success().then(|| variables(&String::from_utf8_lossy(&run.stdout))).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: &str = include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔗️native-chain/🧪️tests/🔣️.json");

    #[test]
    fn the_request_of_every_corpus_case_is_what_the_entry_reads() {
        let corpus: Value = serde_json::from_str(CORPUS).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let body = &case["request"];
            let focus: Vec<String> = body["focus"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect();
            let chain = Chain { cache_root: Path::new(body["cacheRoot"].as_str().unwrap()), lane: body["lane"].as_str().unwrap(), lane_root: Path::new(body["laneRoot"].as_str().unwrap()), scheduler: Path::new(body["scheduler"].as_str().unwrap()), compiler: body["compiler"].as_str().unwrap(), toolchain: body["toolchain"].as_str().unwrap(), focus: &focus, slots: body["slots"].as_u64().unwrap(), workspace_root: Path::new(body["workspaceRoot"].as_str().unwrap()) };
            let mut expected = body.clone();
            expected.as_object_mut().unwrap().remove("lightSlots");
            assert_eq!(request(&chain), expected, "{}", case["id"]);
        }
    }

    #[test]
    fn the_answer_of_every_corpus_case_is_applied_or_refused_whole() {
        let corpus: Value = serde_json::from_str(CORPUS).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let applied = variables(&case["expect"].to_string());
            let off = case["expect"].get("SEMIO_UNIT_CACHE").is_some();
            assert_eq!(applied.is_none(), off, "{}", case["id"]);
            if let Some(rows) = applied { assert_eq!(rows.len(), case["expect"].as_object().unwrap().len(), "{}", case["id"]); }
        }
        assert!(variables("not json").is_none());
        assert!(variables(r#"{"RUSTC_WRAPPER":3}"#).is_none());
        assert!(variables(r#"{"SEMIO_UNIT_CACHE":"off","RUSTC_WRAPPER":""}"#).is_none());
    }
}
