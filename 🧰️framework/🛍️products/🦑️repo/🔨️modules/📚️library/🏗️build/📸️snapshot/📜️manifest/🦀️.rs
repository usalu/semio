//! 📜️ Projects a sealed physical cut into canonical command input bytes.

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::borrow::Cow;
use std::fmt;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::LazyLock;

static SCHEMA: LazyLock<serde_json::Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("manifest protocol")
});
static LOCKS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let rules: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("manifest policy");
    serde_json::from_value(rules["lockfiles"].clone()).expect("manifest lock file names")
});

fn protocol() -> &'static serde_json::Value { &SCHEMA["definitions"]["Protocol"]["const"] }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u8,
    cut: Option<String>,
    entries: Option<BTreeMap<String, Option<String>>>,
    sources: String,
    toolchain: String,
    flags: Vec<String>,
    used: Vec<String>,
}

#[derive(Deserialize)]
struct Text<'a>(#[serde(borrow)] Cow<'a, str>);

struct Entry<'a> { path: Cow<'a, str>, identity: Cow<'a, str>, hash: Option<Cow<'a, str>> }

struct Entries<'a>(Vec<Entry<'a>>);

impl<'de: 'a, 'a> Deserialize<'de> for Entries<'a> {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        struct Rows;
        impl<'de> Visitor<'de> for Rows {
            type Value = Entries<'de>;
            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("a map of paths to fingerprint and hash pairs")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some((Text(path), (Text(identity), hash))) = map.next_entry::<Text<'de>, (Text<'de>, Option<Text<'de>>)>()? {
                    entries.push(Entry { path, identity, hash: hash.map(|Text(value)| value) });
                }
                Ok(Entries(entries))
            }
        }
        reader.deserialize_map(Rows)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cut<'a> {
    version: u8,
    open: bool,
    #[serde(borrow)]
    entries: Entries<'a>,
}

#[derive(Serialize)]
struct Manifest<'a> {
    files: BTreeMap<&'a str, Option<&'a str>>,
    flags: String,
    generated: &'static str,
    lockfiles: BTreeMap<&'a str, Option<&'a str>>,
    sources: &'a str,
    toolchain: &'a str,
    version: u8,
}

fn bounded(reader: impl Read, maximum: u64) -> Result<Vec<u8>, i32> {
    let mut bytes = Vec::new();
    reader.take(maximum + 1).read_to_end(&mut bytes).map_err(|_| 1)?;
    if bytes.len() as u64 > maximum { return Err(75); }
    Ok(bytes)
}

#[path = "../🧊️frozen/🗂️selection/🦀️.rs"]
mod selection;

#[path = "../🧮️digest/🦀️.rs"]
mod digest;

pub(super) fn physical_cut(name: &str) -> Result<Vec<u8>, i32> {
    let path = Path::new(name);
    if !path.is_absolute() || name.chars().count() > 32767 { return Err(2); }
    let file = File::open(path).map_err(|_| 1)?;
    let maximum = protocol()["maximumCutBytes"].as_u64().unwrap();
    let stat = file.metadata().map_err(|_| 1)?;
    if !stat.is_file() || stat.len() > maximum { return Err(75); }
    bounded(file, maximum)
}

fn closed_cut(bytes: &[u8]) -> Result<Cut<'_>, i32> {
    let cut: Cut<'_> = serde_json::from_slice(bytes).map_err(|_| 2)?;
    if cut.version != 1 || cut.open { return Err(2); }
    Ok(cut)
}

pub(super) fn fingerprints(bytes: &[u8]) -> Result<impl Iterator<Item = (Cow<'_, str>, Cow<'_, str>)>, i32> {
    Ok(closed_cut(bytes)?.entries.0.into_iter().map(|row| (row.path, row.identity)))
}

fn project(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let policy = protocol();
    let request: Request = serde_json::from_slice(&super::snapshot_request_bytes(policy["maximumRequestBytes"].as_u64().unwrap(),policy["maximumMilliseconds"].as_u64().unwrap(),cancelled)?).map_err(|_| 2)?;
    if request.version != 1 || request.used.iter().any(String::is_empty) { return Err(2); }
    match (&request.cut, &request.entries) {
        (None, Some(entries)) if !request.used.is_empty() => {
            render(&request, entries.iter().map(|(name, hash)| (name.as_str(), hash.as_deref())), cancelled)
        }
        (Some(name), None) => {
            let raw = physical_cut(name)?;
            let cut = closed_cut(&raw)?;
            render(&request, cut.entries.0.iter().map(|row| (row.path.as_ref(), row.hash.as_deref())), cancelled)
        }
        _ => Err(2),
    }
}

fn render<'a>(request: &'a Request, entries: impl Iterator<Item = (&'a str, Option<&'a str>)>, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    let mut files = BTreeMap::new();
    let mut lockfiles = BTreeMap::new();
    for name in &request.used { files.insert(name.as_str(), None); }
    for (name, hash) in entries {
        if cancelled() { return Err(130); }
        if request.used.is_empty() { files.insert(name, hash); }
        else if let Some(selected) = files.get_mut(name) { *selected = hash; }
        let base = name.rsplit('/').next().unwrap_or(name);
        if LOCKS.iter().any(|lock| lock == base) { lockfiles.insert(name, hash); }
    }
    let manifest = Manifest { files, flags: request.flags.join("\0"), generated: "", lockfiles, sources: &request.sources, toolchain: &request.toolchain, version: 1 };
    let mut output = io::BufWriter::with_capacity(65_536, io::stdout().lock());
    writeln!(output, "{}", protocol()["ready"].as_str().unwrap()).map_err(|_| 1)?;
    serde_json::to_writer(&mut output, &manifest).map_err(|_| 1)?;
    output.flush().map_err(|_| 1)
}

pub(super) fn try_run(argument: &std::ffi::OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if argument != protocol()["argument"].as_str().unwrap() { return digest::try_run(argument, cancelled).or_else(|| selection::try_run(argument, cancelled)); }
    Some(project(cancelled).err().unwrap_or(0))
}
