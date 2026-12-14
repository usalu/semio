//! 📤️ The native binary of a platform as the fleet receives it: an install publishes the binary it built below `<store>/v1/native/<target>/` (content addressed, with the digest of the sources it was built from), and a worker that runs another binary stages the newest one of its own target by itself.
//! @see ../🧬️schema/🔣️.json `Publication` `Record` `Upgrade`
//! @see ../../🥾️entry/🟨️.mjs `nativeUpgradeV1`

use semio_framework_hash::sha256_hex;
use serde_json::{json, Value};
use std::{fs, io, path::{Path, PathBuf}, time::UNIX_EPOCH};

use super::{binary_name, code, installed_digest, is_digest, policy_number, policy_text, stage, ROOT};

/// 🧾️ One published binary: the members of `Record` and the directory that holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record { pub target: String, pub sha256: String, pub bytes: u64, pub source_digest: Option<String>, pub generation: Option<String>, pub published_ms: u64, pub publisher: String, pub directory: PathBuf }

/// 🧮️ The verdict of the upgrade rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upgrade { Absent, Current, Stage(String) }

/// 🔧️ What is known of the installed binary: the sha256 and the modification time of its file, the digest of the sources it was built from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed { pub sha256: Option<String>, pub mtime_ms: Option<u64>, pub source_digest: Option<String> }

fn parent(store: &Path, target: &str) -> PathBuf { policy_directory().into_iter().fold(store.to_owned(), |base, part| base.join(part)).join(target) }

fn policy_directory() -> Vec<String> { ROOT["definitions"]["Publication"]["const"]["directory"].as_array().into_iter().flatten().filter_map(|part| part.as_str().map(str::to_owned)).collect() }

fn parse(value: &Value, directory: PathBuf) -> Option<Record> {
    let digest = |key: &str| value[key].as_str().filter(|text| is_digest(text)).map(str::to_owned);
    let optional = |key: &str| if value[key].is_null() { Some(None) } else { digest(key).map(Some) };
    (value["version"] == 1).then_some(())?;
    Some(Record { target: value["target"].as_str()?.to_owned(), sha256: digest("sha256")?, bytes: value["bytes"].as_u64().filter(|bytes| *bytes > 0)?, source_digest: optional("sourceDigest")?, generation: optional("generation")?, published_ms: value["publishedAtMs"].as_u64().filter(|at| *at > 0)?, publisher: value["publisher"].as_str().filter(|text| !text.is_empty())?.to_owned(), directory })
}

/// 📖️ The records of `target` in the store, newest first (publication time, then sha256 ascending); a directory without a readable, oversized or malformed record is skipped, never trusted.
pub fn records(store: &Path, target: &str) -> Vec<Record> {
    let base = parent(store, target);
    let (limit, count) = (policy_number("maximumRecordBytes"), policy_number("maximumRecords") as usize);
    let mut names: Vec<String> = fs::read_dir(&base).into_iter().flatten().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).filter(|name| !name.starts_with('.')).collect();
    names.sort_by(|left, right| right.cmp(left));
    let mut found: Vec<Record> = names.into_iter().take(count).filter_map(|name| {
        let file = base.join(&name).join(policy_text("record"));
        if fs::metadata(&file).ok()?.len() > limit { return None; }
        let record = parse(&serde_json::from_str(&fs::read_to_string(&file).ok()?).ok()?, base.join(&name))?;
        (record.target == target).then_some(record)
    }).collect();
    found.sort_by(|left, right| right.published_ms.cmp(&left.published_ms).then_with(|| left.sha256.cmp(&right.sha256)));
    found
}

/// 🧮️ The upgrade rule (`Upgrade` of the schema, `UpgradeCase` of the fixture): of the records not older than the maximum age the newest wins; the installed binary is current when it has that sha256 or that source digest; else the baseline is the publication time of the record that names the installed sha256, else the modification time of the installed file, and a newest record not after the baseline is current.
pub fn upgrade(records: &[Record], installed: &Installed, now: u64) -> Upgrade {
    let age = policy_number("maximumAgeMilliseconds");
    let mut held: Vec<&Record> = records.iter().filter(|record| now.saturating_sub(record.published_ms) <= age).collect();
    held.sort_by(|left, right| right.published_ms.cmp(&left.published_ms).then_with(|| left.sha256.cmp(&right.sha256)));
    let Some(top) = held.first() else { return Upgrade::Absent };
    if installed.sha256.as_deref() == Some(&top.sha256) { return Upgrade::Current; }
    if top.source_digest.is_some() && installed.source_digest == top.source_digest {
        let named = records.iter().find(|record| installed.sha256.as_deref() == Some(&record.sha256));
        let superseded = named.is_some_and(|record| record.publisher == top.publisher && record.source_digest == top.source_digest && top.published_ms > record.published_ms);
        return if superseded { Upgrade::Stage(top.sha256.clone()) } else { Upgrade::Current };
    }
    let baseline = records.iter().find(|record| installed.sha256.as_deref() == Some(&record.sha256)).map(|record| record.published_ms).or(installed.mtime_ms).unwrap_or(0);
    if top.published_ms <= baseline { Upgrade::Current } else { Upgrade::Stage(top.sha256.clone()) }
}

/// 🔧️ The installed binary of `entry` as the rule needs it.
pub fn installed(entry: &Path) -> Installed {
    let file = super::binary(entry);
    let mtime = fs::metadata(&file).ok().and_then(|info| info.modified().ok()).and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map(|elapsed| elapsed.as_millis() as u64);
    Installed { sha256: super::file_digest(&file).ok(), mtime_ms: mtime, source_digest: installed_digest(entry) }
}

/// 🧭️ A member of `Publication.bootstrap` of the schema.
fn bootstrap_text(key: &str) -> String { ROOT["definitions"]["Publication"]["const"]["bootstrap"][key].as_str().expect("native bootstrap policy").to_owned() }

/// 🧭️ The name of the payload inside the directory of a record of `target`.
fn payload_name(target: &str) -> String { super::layout(if target.starts_with("win32") { "binaryWindows" } else { "binary" }) }

/// 🧭️ The entry that the updater of every shipped native daemon reads for the sources `digest` (`<store>/v1/bootstrap/code/<digest>`, `Publication.bootstrap` of the schema).
pub fn bootstrap_entry(store: &Path, digest: &str) -> PathBuf {
    let base = ROOT["definitions"]["Publication"]["const"]["bootstrap"]["directory"].as_array().into_iter().flatten().filter_map(|part| part.as_str()).fold(store.to_owned(), |base, part| base.join(part));
    base.join(digest)
}

/// 📤️ Publishes the entry of the shipped updaters for `record` (`Publication.bootstrap` of the schema): a sealed code snapshot named by the source digest of the record whose only file is the binary under its snapshot name, linked to the payload of the record (copied where the volume cannot link); built in a private directory, sealed last, renamed into place and read back (`code::verify`, and the sha256 of the binary must be the one of the record). A record without a source digest writes none. Resolves to whether an entry was written; an intact entry stays.
pub fn publish_bootstrap(store: &Path, record: &Record) -> Result<bool, String> {
    let Some(digest) = &record.source_digest else { return Ok(false) };
    let target = bootstrap_entry(store, digest);
    let name = super::snapshot_name(&record.target);
    let intact = |directory: &Path| code::verify(directory).is_none() && fs::read(name.split('/').fold(directory.join(bootstrap_text("files")), |base, part| base.join(part))).is_ok_and(|bytes| sha256_hex(&bytes) == record.sha256);
    if intact(&target) { return Ok(false); }
    if code::verify(&target).is_none() { return Err(format!("the entry {} is sealed with other content and is never overwritten; its sources changed without their digest / der Eintrag {} ist mit anderem Inhalt versiegelt und wird nie überschrieben; seine Quellen haben sich ohne ihren Digest geändert", &digest[..12], &digest[..12])); }
    let base = code::store_directory(store);
    fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    let temporary = base.join(format!(".tmp-native-{}", super::token()));
    let payload = record.directory.join(payload_name(&record.target));
    let staged = (|| -> Result<(), String> {
        let file = name.split('/').fold(temporary.join(bootstrap_text("files")), |base, part| base.join(part));
        fs::create_dir_all(file.parent().ok_or("no parent")?).map_err(|error| error.to_string())?;
        if fs::hard_link(&payload, &file).is_err() { fs::copy(&payload, &file).map_err(|error| format!("the payload cannot be copied: {error}"))?; }
        super::mark(&file).map_err(|error| error.to_string())?;
        let rows = code::seal_files(&[(name.clone(), file)]).map_err(|error| error.to_string())?;
        if rows.len() != 1 || rows[0]["sha256"] != record.sha256 { return Err("the payload differs from its record".to_owned()); }
        let seal = json!({"version": 1, "digest": digest, "createdMs": record.published_ms, "moduleRoot": bootstrap_text("moduleRoot"), "files": rows});
        fs::write(temporary.join(bootstrap_text("seal")), seal.to_string()).map_err(|error| error.to_string())
    })();
    let finish = staged.and_then(|()| {
        let aside = base.join(format!(".tmp-native-{}-old", super::token()));
        let _ = fs::rename(&target, &aside);
        let renamed = fs::rename(&temporary, &target);
        let _ = fs::remove_dir_all(&aside);
        renamed.map_err(|error| error.to_string())
    });
    if let Err(error) = finish { let _ = fs::remove_dir_all(&temporary); return if intact(&target) { Ok(false) } else { Err(error) }; }
    if !intact(&target) { return Err("the entry fails its check after it was written".to_owned()); }
    Ok(true)
}

/// 🛡️ The source digests that the records of every target name, newest first per target: the code pruning of the store keeps the entries of exactly these digests, so the one the shipped updaters read never goes while a record offers it.
pub fn source_digests(store: &Path) -> Vec<String> {
    let base = policy_directory().into_iter().fold(store.to_owned(), |base, part| base.join(part));
    let mut targets: Vec<String> = fs::read_dir(base).into_iter().flatten().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).filter(|name| !name.starts_with('.')).collect();
    targets.sort();
    targets.iter().flat_map(|target| records(store, target)).filter_map(|record| record.source_digest).collect()
}

/// 📤️ Publishes `file` as the binary of `target`: a directory with the record and the binary appears under its final name in one rename, so a reader never sees half of it; a binary the store already holds changes nothing; the oldest records beyond `keep` are removed. The entry of the shipped updaters (`publish_bootstrap`) is written after the record, also for a record that exists already (so a store published before this layout gains it). Resolves to whether a record was written.
pub fn publish(store: &Path, target: &str, file: &Path, source_digest: Option<&str>, generation: Option<&str>, publisher: &str, now: u64) -> Result<bool, String> {
    let bytes = fs::read(file).map_err(|error| format!("the binary cannot be read: {error}"))?;
    let sha = sha256_hex(&bytes);
    if bytes.is_empty() { return Err("the binary is empty".to_owned()); }
    if let Some(known) = records(store, target).into_iter().find(|record| record.sha256 == sha) { publish_bootstrap(store, &known).map_err(|error| format!("bootstrap entry: {error}"))?; return Ok(false); }
    if let Some(digest) = source_digest { if let Some(other) = records(store, target).into_iter().find(|record| record.source_digest.as_deref() == Some(digest)) { return Err(format!("the source digest {} already names the binary {} of {target} published by {}, not {}; the sources changed without their digest, build again / der Quellen-Digest {} benennt schon die Binärdatei {} von {target}, veröffentlicht von {}, nicht {}; die Quellen haben sich ohne ihren Digest geändert, neu bauen", &digest[..12], &other.sha256[..12], other.publisher, &sha[..12], &digest[..12], &other.sha256[..12], other.publisher, &sha[..12])); } }
    let base = parent(store, target);
    fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    let name = format!("{:0width$}-{}", now, &sha[..16], width = policy_number("timeDigits") as usize);
    let (temporary, last) = (base.join(format!(".{name}.{}.tmp", std::process::id())), base.join(&name));
    let _ = fs::remove_dir_all(&temporary);
    let record = json!({"version": 1, "target": target, "sha256": sha, "bytes": bytes.len(), "sourceDigest": source_digest, "generation": generation, "publishedAtMs": now, "publisher": publisher});
    let written = (|| -> io::Result<()> {
        fs::create_dir_all(&temporary)?;
        fs::write(temporary.join(binary_name()), &bytes)?;
        super::mark(&temporary.join(binary_name()))?;
        fs::write(temporary.join(policy_text("record")), format!("{record}\n"))?;
        fs::rename(&temporary, &last)
    })();
    if let Err(error) = written { let _ = fs::remove_dir_all(&temporary); return Err(error.to_string()); }
    let held = records(store, target);
    let keep = policy_number("keep") as usize;
    for old in held.iter().skip(keep) { let _ = fs::remove_dir_all(&old.directory); }
    if let Some(fresh) = held.iter().take(keep).find(|record| record.sha256 == sha) { publish_bootstrap(store, fresh).map_err(|error| format!("bootstrap entry: {error}"))?; }
    Ok(true)
}

/// 🚚️ The upgrade of one machine: reads the records of the target, applies the rule and, when it says stage, checks the payload against its record (size and sha256), stages it (`stage`: fresh file, `check` must accept it, rename; the digest file names the sources it was built from, else the sha256) and refuses a binary whose self-check names other sources than its record. Resolves to the sha256 that was staged, `None` when nothing was due.
pub fn upgrade_from_store(entry: &Path, store: &Path, target: &str, now: u64, check: &dyn Fn(&Path) -> Result<Option<String>, String>) -> Result<Option<String>, String> {
    let held = records(store, target);
    let Upgrade::Stage(sha) = upgrade(&held, &installed(entry), now) else { return Ok(None) };
    let record = held.iter().find(|record| record.sha256 == sha).ok_or("the record vanished")?;
    let file = record.directory.join(binary_name());
    let bytes = fs::read(&file).map_err(|error| format!("the published binary cannot be read: {error}"))?;
    if bytes.len() as u64 != record.bytes || sha256_hex(&bytes) != record.sha256 { return Err(format!("the published binary {} does not match its record", &sha[..12])); }
    let accept = |fresh: &Path| -> Result<(), String> {
        let digest = check(fresh)?;
        if let (Some(wanted), Some(found)) = (&record.source_digest, &digest) { if wanted != found { return Err(format!("self-check: the binary was built from {} and not from {} of its record", &found[..12], &wanted[..12])); } }
        Ok(())
    };
    let source = record.source_digest.clone().unwrap_or_else(|| record.sha256.clone());
    stage(entry, &file, &source, &accept)?;
    Ok(Some(sha))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
