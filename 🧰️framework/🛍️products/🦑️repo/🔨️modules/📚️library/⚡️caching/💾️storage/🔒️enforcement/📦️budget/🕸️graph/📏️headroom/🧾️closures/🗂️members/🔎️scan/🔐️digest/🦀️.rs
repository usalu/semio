//! 🔐️ Verifies the physical bytes of graph cache members beneath the issued image root.

use semio_framework_filesystem_workspace::{IndexedFile, IndexedRead, Workspace};
use semio_framework_hash::{hex_lower,Sha256};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io::{self, BufRead, Read, Write}, path::Path, process::Command, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("authored verification contract")["definitions"]["Protocol"]["const"].clone());
static STORAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../🧬️schema/🔣️.json")).expect("authored graph storage contract")["definitions"]["Protocol"]["const"].clone());

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Begin { version: u8, root: String, identity: DirectoryIdentity }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectoryIdentity { device: String, index: String }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadMember { path: String, stamp: Value }

fn proof(stamp: &str) -> Option<IndexedFile> {
    let (index, rest) = stamp.split_once(':')?;
    let (bytes, modified) = rest.split_once(':')?;
    let decimal = |value:&str| !value.is_empty() && value.bytes().all(|byte|byte.is_ascii_digit());
    if !decimal(index) || !decimal(bytes) || !decimal(modified.strip_prefix('-').unwrap_or(modified)) { return None; }
    Some(IndexedFile { index:index.parse().ok()?,bytes:bytes.parse().ok()?,modified_ns:modified.parse().ok()? })
}

fn read(workspace: &Workspace, request: &ReadMember, cancelled: &dyn Fn() -> bool) -> Value {
    let refused = || json!({"status":"refused"});
    let Some((namespace, file)) = request.path.split_once('/') else { return refused(); };
    let expected = match request.stamp.as_str() {
        Some(stamp) if matches!(namespace,"inference"|"generations") => match proof(stamp) {
            Some(proof) => Some(proof),
            None => return refused(),
        },
        None if request.stamp.is_null() && STORAGE["namespaces"].as_array().expect("authored closure namespaces").iter().any(|value|value == namespace)
            && file.strip_suffix(".json").is_some_and(|id| id.len() == 64 && id.bytes().all(|value| matches!(value,b'0'..=b'9'|b'a'..=b'f'))) => None,
        _ => return refused(),
    };
    let maximum = STORAGE["maximumFileBytes"].as_u64().expect("authored verification bound");
    let mut sha = Sha256::new();
    match workspace.observe_indexed_bytes(&request.path,maximum,expected,cancelled,&mut |chunk| sha.update(chunk)) {
        Ok(IndexedRead::Observed) => {
            let digest = hex_lower(&sha.finalize());
            json!({"status":"hashed","digest":digest})
        }
        Ok(IndexedRead::Missing) => json!({"status":"missing"}),
        Ok(IndexedRead::Stale) => json!({"status":"stale"}),
        Err(_) => refused(),
    }
}

fn frame(input: &mut impl BufRead, buffer: &mut String) -> io::Result<bool> {
    buffer.clear();
    let maximum = POLICY["maximumFrameBytes"].as_u64().expect("authored frame limit");
    if input.take(maximum+1).read_line(buffer)? == 0 { return Ok(false); }
    if buffer.len() as u64 > maximum || !buffer.ends_with('\n') {
        return Err(io::Error::other("Bounded graph verification frame required"));
    }
    Ok(true)
}

fn send(output: &mut impl Write, value: &Value) -> io::Result<()> {
    serde_json::to_writer(&mut *output,value)?;
    output.write_all(b"\n")?;
    output.flush()
}

fn run(mut input: impl BufRead, mut output: impl Write, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let mut buffer = String::new();
    if !frame(&mut input,&mut buffer)? { return Err(io::Error::other("Graph verification root required")); }
    let Begin { version,root,identity } = serde_json::from_str(&buffer)?;
    if version != 1 || !Path::new(&root).is_absolute() { return Err(io::Error::other("Absolute graph verification root required")); }
    let workspace = Workspace::new(root).map_err(io::Error::other)?;
    let (device,index) = workspace.root_identity().map_err(io::Error::other)?;
    if identity.device != device.to_string() || identity.index != index.to_string() {
        return Err(io::Error::other("Graph verification image identity changed / Identität des Graph-Abbilds hat sich geändert"));
    }
    send(&mut output,&json!({"version":1}))?;
    while frame(&mut input,&mut buffer)? {
        let request = serde_json::from_str(&buffer)?;
        let result = read(&workspace,&request,cancelled);
        if cancelled() { return Err(io::Error::new(io::ErrorKind::Interrupted,"Graph verification cancelled")); }
        send(&mut output,&result)?;
    }
    Ok(())
}

/// 🚪️ Starts the internal read-only verifier selected by the issued cache command.
pub fn try_run(arguments: &[std::ffi::OsString], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if arguments.len() != 1 || arguments[0] != POLICY["argument"].as_str()? { return None; }
    Some(match run(io::stdin().lock(),io::stdout().lock(),cancelled) {
        Ok(()) => 0,
        Err(failure) if failure.kind() == io::ErrorKind::Interrupted => 130,
        Err(failure) => { eprintln!("{failure}"); 2 }
    })
}

/// 🪪️ Connects the captured build command to the selected frontend's read-only verifier.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(POLICY["environment"].as_str().expect("authored worker environment"),executable);
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
