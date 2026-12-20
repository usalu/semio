//! 🪪️ Derives the graph host's implementation and endpoint from the authored policy.

use super::{host_policy, Environment, LIBRARY};
use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SEALED: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../🏛️sealed/🔣️.json")).expect("sealed door policy"));

pub(super) fn digest(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[path = "revision.rs"]
mod revision;

pub(super) fn implementation(root: &Path, env: Environment<'_>) -> Option<String> {
    implementation_from(root, env, |path| fs::read(path))
}

fn implementation_from(root: &Path, env: Environment<'_>, mut read: impl FnMut(&Path) -> std::io::Result<Vec<u8>>) -> Option<String> {
    let seal = env(SEALED["modeVariable"].as_str()?).unwrap_or_default();
    let mode = if seal.is_empty() { SEALED["defaultMode"].as_str()? } else { &seal };
    if !mode.eq_ignore_ascii_case("live") || env("SEMIO_SOURCE_SNAPSHOT").is_some() { return None; }
    let library = root.join(LIBRARY);
    let schema = library.join("🏡️resident/🧬️schema/🔣️.json");
    let bytes = read(&schema).ok()?;
    if bytes != include_bytes!("../../../🧬️schema/🔣️.json").as_slice()
        && serde_json::from_slice::<Value>(&bytes).ok()? != *super::SCHEMA { return None; }
    if let Some(selected) = env("SEMIO_SEALED_DOOR_DIGEST").filter(|value| digest(value, 64)) { return Some(selected); }
    let mut checked = Some(bytes);
    let revision = revision::revision_from(&library, &host_policy()["serviceRevisionFiles"], |file| {
        if file == schema {
            checked.take().ok_or_else(|| std::io::ErrorKind::InvalidData.into())
        } else {
            read(file)
        }
    })?;
    Some(sha256_hex(format!("live\0{}\0{seal}\0{revision}", root.to_str()?).as_bytes()))
}

pub(super) struct Runtime {
    pub(super) directory: PathBuf,
    pub(super) endpoint: PathBuf,
    pub(super) state: PathBuf,
    pub(super) tag: String,
}

pub(super) fn checkout(start: &Path) -> Option<PathBuf> {
    let start = semio_framework_agent_sessions::physical(start);
    if !start.is_absolute() || start.to_str().is_none() { return None; }
    Some(start.ancestors().find(|ancestor| ancestor.join(".git").exists() || ancestor.join(".🧬semio").exists())
        .map_or_else(|| start.clone(), Path::to_owned))
}

pub(super) fn runtime(implementation: &str, checkout: &Path, env: Environment<'_>) -> Option<Runtime> {
    let state = machine_state::identity(checkout, env).unwrap_or_default();
    let tag = sha256_hex(format!("semio-repo-host-v2\0{implementation}\0{}\0{}", checkout.to_str()?, state.to_str()?).as_bytes())[..12].to_owned();
    #[cfg(unix)]
    let (directory, endpoint) = {
        let uid = super::super::transport::user_id();
        let base = env("XDG_RUNTIME_DIR").filter(|path| !path.is_empty())
            .or_else(|| env("TMPDIR").filter(|path| !path.is_empty()).map(|path| path.trim_end_matches('/').to_owned()))
            .unwrap_or_else(|| "/tmp".into());
        let base = Path::new(&base);
        let socket = format!("h-{tag}.sock");
        [base.join("semio-repo").join(uid.to_string()), base.join(format!("sr{uid}"))].into_iter()
            .map(|path| { let directory = machine_state::normalize(&path); let endpoint = directory.join(&socket); (directory, endpoint) })
            .find(|(_, endpoint)| endpoint.as_os_str().len() <= 96)?
    };
    #[cfg(windows)]
    let (directory, endpoint) = {
        let base = env("LOCALAPPDATA").filter(|value| !value.is_empty()).map_or_else(std::env::temp_dir, PathBuf::from);
        (machine_state::normalize(&base.join("semio").join("repo").join("host")), PathBuf::from(format!(r"\\.\pipe\semio-repo-host--1-{tag}")))
    };
    Some(Runtime { directory, endpoint, state, tag })
}

#[cfg(test)]
#[path = "../../../🧪️tests/🩺️status-native/policy.rs"]
mod policy_tests;
