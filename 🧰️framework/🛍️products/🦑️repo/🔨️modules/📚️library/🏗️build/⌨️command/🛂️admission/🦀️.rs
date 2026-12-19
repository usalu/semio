//! 🛂 Resolves native public build requests against the selected checkout's physical contract.

use super::version::{self, build_operation_index};
use std::path::{Path, PathBuf};

#[path = "🤝️compatibility/🦀️.rs"]
mod compatibility;

#[path = "🔁️reinstall/🦀️.rs"]
pub(super) mod reinstall;

fn ordinary_arguments<'a>(args: &'a [String], owner: &str, offload: bool) -> Option<Vec<&'a str>> {
    let at = build_operation_index(args)?;
    let nested = (args[at] == "build").then_some(at);
    let at = match nested { Some(index) => index + 1 + build_operation_index(&args[index+1..])?, None => at };
    if args[at] != owner { return None; }
    let mut args = args.iter().enumerate();
    let mut tail = Vec::new();
    while let Some((index, word)) = args.next() {
        if index == at || nested == Some(index) { continue; }
        if word == "--" { tail.push(word); tail.extend(args.map(|(_, word)| word)); break; }
        let (flag, value) = word.split_once('=').map_or((word.as_str(), None), |(key,value)| (key,Some(value)));
        let allowed: &[&str] = match flag {
            "-h" | "--help" | "--service" => return None,
            "--offload" if offload => { tail.push(word); continue; }
            "--offload" => return None,
            "--language" => &["en", "de"],
            "--tool" => &["nx", "bazel", "semio"],
            "--workers" => &["on", "off"],
            "--graph-policy" => &["fresh", "current"],
            _ => { tail.push(word); continue; }
        };
        let value = value.or_else(|| args.next().map(|(_,word)| word.as_str()))?;
        if !allowed.contains(&value) { return None; }
    }
    Some(tail.into_iter().map(String::as_str).collect())
}

/// 🔓 The private variables of a calling script envelope or source snapshot: a native owner of the call takes the call as its own and releases them from its process, so no child inherits them.
pub(super) const PRIVATE_CALLER: [&str; 4] = ["SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"];

/// 🔓 Removes {@link PRIVATE_CALLER} from this process.
pub(super) fn release_private_caller() { for name in PRIVATE_CALLER { std::env::remove_var(name); } }

/// 🧬 Whether the process runs inside a Script envelope or a source snapshot (inherited `SEMIO_SCRIPT_PROCESS_INVOCATION` or `SEMIO_SOURCE_SNAPSHOT*`): such a call is not an ordinary ingress, so the native gate declines it and the full front door, which owns the envelope's declared launches, serves it.
pub(super) fn inherited_snapshot(env: &dyn Fn(&str) -> Option<String>) -> bool {
    PRIVATE_CALLER.iter().any(|name| env(name).is_some_and(|value| !value.is_empty()))
}

/// 📌 The variable that pins the contract of a nested call: the digest of the contract of the run's snapshot, set by `nativeCargoEnvironmentV1`.
const CONTRACT_PIN: &str = "SEMIO_NATIVE_CARGO_CONTRACT_SHA256";

/// 📖 What the one resolver of the live contract found: no file at the path, or its bytes.
pub(super) enum Live<'a> { Absent, Bytes(&'a [u8]) }

/// ⚖ The verdict on the contract of a call: admitted, stale (the contract changed in a behavioural way the binary does not embed) or missing (no file at the resolved path, so the binary predates a move of the contract).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ContractState { Admitted, Stale, Missing }

/// 🧾 The verdict of one call against the contract this binary embeds: a pin equal to the digest of the embedded contract admits it without reading anything; else the live file of the checkout must be compatible with the embedded contract, which holds for any change of message text, description or additive optional field and fails for every behavioural one (see `🧬️schema/🤝️compatibility.json`).
pub(super) fn contract_state(pin: Option<&str>, embedded: &str, live: Live<'_>) -> ContractState {
    let pin = pin.filter(|digest| !digest.is_empty());
    if pin.is_some_and(|digest| semio_framework_hash::sha256_hex(embedded.as_bytes()) == digest) { return ContractState::Admitted; }
    match live {
        Live::Absent => if pin.is_some() { ContractState::Stale } else { ContractState::Missing },
        Live::Bytes(bytes) => if compatibility::compatible(embedded, bytes) { ContractState::Admitted } else { ContractState::Stale },
    }
}

/// 🧾 Whether the contract this binary embeds is the one the call is admitted against.
#[cfg(test)]
pub(super) fn contract_admitted(pin: Option<&str>, embedded: &str, live: Option<&[u8]>) -> bool {
    contract_state(pin, embedded, live.map_or(Live::Absent, Live::Bytes)) == ContractState::Admitted
}

/// 📍 The one resolver of the live contract of a checkout: the path below the root.
fn live_contract_path(root: &Path, contract_path: &str) -> PathBuf { root.join(contract_path) }

/// 📖 Reads the live contract through the resolver: its bytes (at most a mebibyte, a larger file is stale) or nothing when the file is not there.
fn read_live(path: &Path) -> Option<Vec<u8>> {
    let size = std::fs::metadata(path).ok()?.len();
    if size > 1 << 20 { return Some(Vec::new()); }
    std::fs::read(path).ok()
}

/// 🕰 Why a call was refused for its contract: the binary is older or newer than the contract (`Stale`), or the checkout has no contract at the resolved path (`Missing`, with that path), else nothing.
pub(super) fn contract_refusal(contract_path: &str, contract: &str) -> Option<(ContractState, PathBuf)> {
    let env = |name: &str| std::env::var(name).ok();
    let pin = env(CONTRACT_PIN).filter(|digest| !digest.is_empty());
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok().flatten().and_then(|root| root.canonicalize().ok())?;
    let path = live_contract_path(&root, contract_path);
    let live = read_live(&path);
    match contract_state(pin.as_deref(), contract, live.as_deref().map_or(Live::Absent, Live::Bytes)) { ContractState::Admitted => None, state => Some((state, path)) }
}

pub(super) fn read<'a>(args: &'a [String], owner: &str, contract_path: &str, contract: &str) -> Option<(Vec<&'a str>, PathBuf)> { read_with(args, owner, contract_path, contract, false) }

/// 🛂 Reads the request of an owner that runs inside a calling script envelope or snapshot and takes `--offload` itself.
pub(super) fn read_native<'a>(args: &'a [String], owner: &str, contract_path: &str, contract: &str) -> Option<(Vec<&'a str>, PathBuf)> { read_with(args, owner, contract_path, contract, true) }

fn read_with<'a>(args: &'a [String], owner: &str, contract_path: &str, contract: &str, native: bool) -> Option<(Vec<&'a str>, PathBuf)> {
    let tail = ordinary_arguments(args, owner, native)?;
    let env = |name: &str| std::env::var(name).ok();
    for (name, allowed) in [
        ("SEMIO_BUILD_TOOL", &["nx", "bazel", "semio"][..]),
        ("SEMIO_BUILD_WORKERS", &["on", "off", ""][..]),
        ("SEMIO_BUILD_GRAPH_POLICY", &["fresh", "current", ""][..]),
        ("SEMIO_BUILD_MODE", &["prototype", "release"][..]),
    ] {
        if env(name).is_some_and(|value| !allowed.contains(&value.as_str())) { return None; }
    }
    if !native && inherited_snapshot(&env) { return None; }
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??.canonicalize().ok()?;
    let pin = env(CONTRACT_PIN).filter(|digest| !digest.is_empty());
    let live = read_live(&live_contract_path(&root, contract_path));
    if contract_state(pin.as_deref(), contract, live.as_deref().map_or(Live::Absent, Live::Bytes)) != ContractState::Admitted { return None; }
    Some((tail, root))
}

pub(super) fn refuse(root: &Path, args: &[String], diagnostic: impl FnOnce(&str) -> String) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    if !matches!(language, "en" | "de") { return None; }
    eprintln!("{}", diagnostic(language));
    Some(2)
}

#[cfg(test)]
mod tests {
    use super::{contract_admitted, inherited_snapshot};
    use serde_json::{json, Value};

    #[test]
    fn a_call_inside_a_snapshot_or_script_envelope_is_not_an_ordinary_ingress() {
        let with = |set: &'static str, value: &'static str| move |name: &str| (name == set).then(|| value.to_owned());
        for name in ["SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"] {
            assert!(inherited_snapshot(&with(name, "x")), "{name}");
            assert!(!inherited_snapshot(&with(name, "")), "an empty {name} names nothing");
        }
        assert!(!inherited_snapshot(&|_| None));
        assert!(!inherited_snapshot(&with("SEMIO_SOURCE_SNAPSHOT_MODE", "off")));
    }

    #[test]
    fn a_native_owner_takes_offload_and_the_others_decline_it() {
        let words = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<String>>();
        let args = words("cargo --store=shared --offload=never -- check");
        assert!(super::ordinary_arguments(&args, "cargo", false).is_none());
        assert_eq!(super::ordinary_arguments(&args, "cargo", true).unwrap(), ["--store=shared", "--offload=never", "--", "check"]);
    }

    #[test]
    fn the_contract_is_admitted_against_the_pin_of_the_run_or_else_the_live_file() {
        let vector: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧱️contract-pin/🔣️.json")).unwrap();
        let embedded = vector["embedded"].as_str().unwrap();
        assert_eq!(semio_framework_hash::sha256_hex(embedded.as_bytes()), vector["embeddedSha256"].as_str().unwrap());
        for case in vector["cases"].as_array().unwrap() {
            let pin = match case["pin"].as_str() { Some("embedded") => Some(vector["embeddedSha256"].as_str().unwrap()), Some("other") => Some(vector["otherSha256"].as_str().unwrap()), Some(text) => Some(text), None => None };
            let live = case["live"].as_str().map(str::as_bytes);
            assert_eq!(contract_admitted(pin, embedded, live), case["admitted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn the_classification_matches_the_vectors_and_the_real_cargo_contract() {
        use super::compatibility::{compatible_with, edit, policy, project};
        let vector: Value = serde_json::from_str(include_str!("🧪️tests/🤝️compatibility/🔣️.json")).unwrap();
        let real: Value = serde_json::from_str(semio_framework_repo_cargo_request::CONTRACT).unwrap();
        for case in vector["cases"].as_array().unwrap() {
            let base = if case["base"] == json!("cargo") { real.clone() } else { vector["bases"][case["base"].as_str().unwrap()].clone() };
            let mut live = base.clone();
            for step in case["edits"].as_array().unwrap() { edit(&mut live, step); }
            assert_eq!(compatible_with(policy(), &base, &live), case["compatible"].as_bool().unwrap(), "{}", case["name"]);
        }
        for case in vector["declarations"].as_array().unwrap() {
            let paths: Vec<Vec<String>> = case["paths"].as_array().unwrap().iter().map(|path| path.as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_owned()).collect()).collect();
            let base = vector["bases"][case["base"].as_str().unwrap()].clone();
            let mut live = base.clone();
            for step in case["edits"].as_array().unwrap() { edit(&mut live, step); }
            let verdict = match (project(&base, &paths), project(&live, &paths)) { (Some(known), Some(now)) => compatible_with(policy(), &known, &now), _ => false };
            assert_eq!(verdict, case["compatible"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn a_contract_is_compatible_with_itself_and_never_with_a_text_that_is_not_json() {
        assert!(super::compatibility::compatible("{\"a\":1}", b"{\"a\":1}"));
        assert!(super::compatibility::compatible("{\"a\":1}", b"{ \"a\": 1 }"));
        assert!(!super::compatibility::compatible("{\"a\":1}", b"{"));
        assert!(!super::compatibility::compatible("{\"a\":1}", b"{\"a\":1,\"b\":{\"c\":1,\"c\":2}}"));
        assert!(super::compatibility::compatible("{\"a\":[{\"c\":1},{\"c\":1}]}", b"{\"a\": [{\"c\": 1}, {\"c\": 1}]}"));
    }

    #[test]
    fn a_source_fenced_cargo_contract_refuses_the_older_contract() {
        let current: Value = serde_json::from_str(semio_framework_repo_cargo_request::CONTRACT).unwrap();
        let mut old = current.clone();
        old["definitions"]["Policy"]["properties"]["options"]["properties"].as_object_mut().unwrap().remove("sourceRoot");
        old["definitions"]["Policy"]["properties"]["options"]["required"].as_array_mut().unwrap().retain(|value| value != "sourceRoot");
        old["definitions"]["Configuration"]["const"]["options"].as_object_mut().unwrap().remove("sourceRoot");
        old["definitions"]["Request"]["properties"].as_object_mut().unwrap().remove("sourceRoot");
        old["definitions"]["RequestExpectation"]["properties"].as_object_mut().unwrap().remove("sourceRoot");
        let old = old.to_string();
        let pin = semio_framework_hash::sha256_hex(semio_framework_repo_cargo_request::CONTRACT.as_bytes());
        assert!(!contract_admitted(Some(&pin), &old, Some(semio_framework_repo_cargo_request::CONTRACT.as_bytes())));
    }
}
