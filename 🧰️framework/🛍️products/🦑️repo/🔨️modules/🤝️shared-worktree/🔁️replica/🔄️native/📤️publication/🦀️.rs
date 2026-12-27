//! 📤️ The native binary of a platform as the fleet receives it: an install publishes the binary it built below `<store>/v1/native/<target>/` (content addressed, with the digest of the sources it was built from and the members of its release), a worker that runs another binary stages the newest promoted one of its own target by itself, and a withdrawn record is never staged, promoted or kept as the promoted one.
//! @see ../🧬️schema/🔣️.json `Publication` `Record` `Upgrade` `Withdrawal` `Prune`
//! @see ../../🥾️entry/🟨️.mjs `nativeUpgradeV1`

use semio_framework_hash::{hex_lower, sha256_hex, Sha256};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{fs, io::{self, Read}, path::{Path, PathBuf}, sync::LazyLock, time::UNIX_EPOCH};

use super::{binary_name, code, installed_digest, is_digest, policy_number, policy_text, stage, ROOT};

/// 🧾️ One published binary: the members of `Record`, the release members its `release.json` names, the directory that holds it, whether a promotion marker holds and the reason of a withdrawal marker that holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record { pub target: String, pub sha256: String, pub bytes: u64, pub source_digest: Option<String>, pub generation: Option<String>, pub published_ms: u64, pub publisher: String, pub release: Option<Release>, pub directory: PathBuf, pub promoted: bool, pub withdrawn: Option<String> }

/// 📎️ The members of the release a record holds beside its binary (`release.json`, `RecordRelease` of the schema): the sha256 of the receipt, of the dispatcher it names and of the native inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release { pub receipt: String, pub dispatcher: Option<String>, pub inputs: String }

/// 🧮️ The verdict of the upgrade rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upgrade { Absent, Current, Stage(String) }

/// 🔧️ What is known of the installed binary: the sha256 and the modification time of its file, the digest of the sources it was built from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed { pub sha256: Option<String>, pub mtime_ms: Option<u64>, pub source_digest: Option<String> }

fn parent(store: &Path, target: &str) -> PathBuf { policy_directory().into_iter().fold(store.to_owned(), |base, part| base.join(part)).join(target) }

fn policy_directory() -> Vec<String> { ROOT["definitions"]["Publication"]["const"]["directory"].as_array().into_iter().flatten().filter_map(|part| part.as_str().map(str::to_owned)).collect() }

static RECORD: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"definitions": ROOT["definitions"], "$ref": "#/definitions/Record"});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native publication record schema")
});

static RELEASE: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"definitions": ROOT["definitions"], "$ref": "#/definitions/RecordRelease"});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native release schema")
});

static WITHDRAWAL: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"definitions": ROOT["definitions"], "$ref": "#/definitions/Withdrawal"});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native withdrawal schema")
});

static PROMOTION: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"definitions": ROOT["definitions"], "$ref": "#/definitions/Promotion"});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native promotion schema")
});

/// 🏷️ The proof of a promotion marker (`Promotion` of the schema, twin of `nativePromotionProofV1`): sha256 of the proof prefix, target, sha256, source digest (empty when none), flight and promotion time joined by NUL.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `proof`
pub fn promotion_proof(target: &str, sha256: &str, source_digest: Option<&str>, flight: &str, promoted_ms: u64) -> String {
    let prefix = ROOT["definitions"]["Publication"]["const"]["promotion"]["proofPrefix"].as_str().expect("promotion proof prefix");
    sha256_hex(format!("{prefix}\0{target}\0{sha256}\0{}\0{flight}\0{promoted_ms}", source_digest.unwrap_or("")).as_bytes())
}

/// 🏅️ Whether `marker` promotes `record` (twin of `nativePromotionHoldsV1`): a marker of the shape of `Promotion` that names the target, sha256 and source digest of the record and carries the proof of its fields.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `promotion`
pub fn promotion_holds(record: &Record, marker: &Value) -> bool {
    if !marker.is_object() || PROMOTION.validate_json(&marker.to_string()).is_err() { return false; }
    let source = marker["sourceDigest"].as_str();
    marker["target"] == record.target.as_str() && marker["sha256"] == record.sha256.as_str() && source == record.source_digest.as_deref()
        && marker["proof"].as_str() == Some(promotion_proof(&record.target, &record.sha256, source, marker["flight"].as_str().unwrap_or(""), marker["promotedAtMs"].as_u64().unwrap_or(0)).as_str())
}

fn marker_of(directory: &Path, kind: &str) -> Value {
    let policy = &ROOT["definitions"]["Publication"]["const"][kind];
    let (name, limit) = (policy["file"].as_str().expect("marker file"), policy["maximumBytes"].as_u64().expect("marker limit"));
    let mut text = String::new();
    let read = fs::File::open(directory.join(name)).and_then(|file| file.take(limit.saturating_add(1)).read_to_string(&mut text));
    if read.is_err() || text.len() as u64 > limit { return Value::Null; }
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

fn policy_promotion_file() -> String { ROOT["definitions"]["Publication"]["const"]["promotion"]["file"].as_str().expect("promotion file").to_owned() }

/// 🗣️ A text of `WithdrawalText` in both languages with `{sha}`, `{target}` and `{reason}` filled in.
fn withdrawal_text(key: &str, sha: &str, target: &str, reason: &str) -> String {
    let text = &ROOT["definitions"]["WithdrawalText"]["const"][key];
    let fill = |language: &str| text[language].as_str().expect("withdrawal text").replace("{sha}", sha.get(..12).unwrap_or(sha)).replace("{target}", target).replace("{reason}", reason);
    format!("{} / {}", fill("en"), fill("de"))
}

/// 🚮️ Whether `marker` withdraws `record` (`Withdrawal` of the schema, twin of `nativeWithdrawalHoldsV1`): a marker of the shape of `Withdrawal` (a reason of at most `maximumReasonCharacters` characters) that names the target and sha256 of the record.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `withdrawal`
pub fn withdrawal_holds(record: &Record, marker: &Value) -> bool {
    let limit = ROOT["definitions"]["Publication"]["const"]["withdrawal"]["maximumReasonCharacters"].as_u64().unwrap_or(0) as usize;
    marker.is_object() && WITHDRAWAL.validate_json(&marker.to_string()).is_ok() && marker["reason"].as_str().is_some_and(|reason| reason.chars().count() <= limit)
        && marker["target"] == record.target.as_str() && marker["sha256"] == record.sha256.as_str()
}

/// 🚮️ The verb `withdraw` (twin of `withdrawNativeV1`): writes the marker of the record `sha256` of `target` with its reason and who withdraws by a rename; `Ok(false)` when it was withdrawn already. A withdrawn record is never staged, promoted or adopted.
pub fn withdraw(store: &Path, target: &str, sha256: &str, reason: &str, by: &str, now: u64) -> Result<bool, String> {
    let limit = ROOT["definitions"]["Publication"]["const"]["withdrawal"]["maximumReasonCharacters"].as_u64().unwrap_or(0) as usize;
    if reason.trim().is_empty() || reason.chars().count() > limit || by.is_empty() || by.len() > 128 { return Err(withdrawal_text("reason", sha256, target, "")); }
    let record = records(store, target).into_iter().find(|record| record.sha256 == sha256).ok_or_else(|| withdrawal_text("missing", sha256, target, ""))?;
    if record.withdrawn.is_some() { return Ok(false); }
    let marker = json!({"version": 1, "target": target, "sha256": sha256, "reason": reason, "by": by, "withdrawnAtMs": now});
    let file = ROOT["definitions"]["Publication"]["const"]["withdrawal"]["file"].as_str().expect("withdrawal file");
    let (last, part) = (record.directory.join(file), record.directory.join(format!("{file}.{}.tmp", std::process::id())));
    fs::write(&part, format!("{marker}\n")).and_then(|()| fs::rename(&part, &last)).map_err(|error| { let _ = fs::remove_file(&part); format!("the withdrawal cannot be written: {error}") })?;
    Ok(true)
}

/// ✂️ The records a publication keeps (`Prune` of the schema, `PruneCase` of the fixture, twin of `nativeKeptV1`): the newest `keep` (publication time, then sha256 ascending) and the newest promoted record that is not withdrawn, newest first.
pub fn kept(held: &[Record], keep: usize) -> Vec<&Record> {
    let mut ordered: Vec<&Record> = held.iter().collect();
    ordered.sort_by(|left, right| right.published_ms.cmp(&left.published_ms).then_with(|| left.sha256.cmp(&right.sha256)));
    let mut stay: Vec<&Record> = ordered.iter().take(keep).copied().collect();
    if let Some(promoted) = ordered.iter().find(|record| record.promoted && record.withdrawn.is_none()) { if !stay.iter().any(|record| record.sha256 == promoted.sha256) { stay.push(promoted); } }
    stay
}

/// 🚀️ The verb of a landed flight (twin of `promoteNativeV1`): writes the marker of the binary `sha256` (default the newest record) of `target` into its record directory by a rename; `Ok(false)` when it was promoted already.
pub fn promote(store: &Path, target: &str, sha256: Option<&str>, flight: &str, now: u64) -> Result<bool, String> {
    if flight.is_empty() || flight.len() > 128 { return Err("a promotion names its flight".to_owned()); }
    let held = records(store, target);
    let record = match sha256 { None => held.first(), Some(wanted) => held.iter().find(|record| record.sha256 == wanted) }.ok_or_else(|| format!("no published native binary of {target}"))?;
    if record.withdrawn.is_some() { return Err(withdrawal_text("refusedPromotion", &record.sha256, target, "")); }
    if record.promoted { return Ok(false); }
    let proof = promotion_proof(target, &record.sha256, record.source_digest.as_deref(), flight, now);
    let marker = json!({"version": 1, "target": target, "sha256": record.sha256, "sourceDigest": record.source_digest, "flight": flight, "promotedAtMs": now, "proof": proof});
    let (file, part) = (record.directory.join(policy_promotion_file()), record.directory.join(format!("{}.{}.tmp", policy_promotion_file(), std::process::id())));
    fs::write(&part, format!("{marker}\n")).and_then(|()| fs::rename(&part, &file)).map_err(|error| { let _ = fs::remove_file(&part); format!("the promotion cannot be written: {error}") })?;
    Ok(true)
}

fn valid_target(target: &str) -> bool {
    let Some((os, arch)) = target.split_once('-') else { return false };
    let lower_or_digit = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    target.len() <= 64 && !os.is_empty() && !arch.is_empty()
        && os.bytes().all(lower_or_digit)
        && arch.bytes().all(|b| lower_or_digit(b) || b == b'_')
}

fn parse(value: &Value, directory: PathBuf) -> Option<Record> {
    let digest = |key: &str| value[key].as_str().filter(|text| is_digest(text)).map(str::to_owned);
    let optional = |key: &str| if value[key].is_null() { Some(None) } else { digest(key).map(Some) };
    (value["version"] == 1).then_some(())?;
    let release = release_of(&directory);
    Some(Record { target: value["target"].as_str()?.to_owned(), sha256: digest("sha256")?, bytes: value["bytes"].as_u64().filter(|bytes| *bytes > 0)?, source_digest: optional("sourceDigest")?, generation: optional("generation")?, published_ms: value["publishedAtMs"].as_u64().filter(|at| *at > 0)?, publisher: value["publisher"].as_str().filter(|text| !text.is_empty())?.to_owned(), release, directory, promoted: false, withdrawn: None })
}

/// 📎️ The release members named by `release.json` of a record directory (`RecordRelease` of the schema), `None` without one or for one that is oversized or not of the shape.
fn release_of(directory: &Path) -> Option<Release> {
    let limit = policy_number("maximumRecordBytes");
    let mut text = String::new();
    fs::File::open(directory.join(ROOT["definitions"]["Publication"]["const"]["release"]["file"].as_str()?)).ok()?.take(limit.saturating_add(1)).read_to_string(&mut text).ok()?;
    if text.len() as u64 > limit || RELEASE.validate_json(&text).is_err() { return None; }
    let value: Value = serde_json::from_str(&text).ok()?;
    Some(Release { receipt: value["receipt"].as_str()?.to_owned(), dispatcher: value["dispatcher"].as_str().map(str::to_owned), inputs: value["inputs"].as_str()?.to_owned() })
}

/// 📖️ The records of `target` in the store, newest first (publication time, then sha256 ascending); a directory without a readable, oversized or malformed record is skipped, never trusted; a withdrawn record is never promoted.
pub fn records(store: &Path, target: &str) -> Vec<Record> {
    if !valid_target(target) { return Vec::new(); }
    let base = parent(store, target);
    let (limit, count) = (policy_number("maximumRecordBytes"), policy_number("maximumRecords") as usize);
    let mut names: Vec<String> = fs::read_dir(&base).into_iter().flatten().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).filter(|name| !name.starts_with('.')).collect();
    names.sort_by(|left, right| right.cmp(left));
    let mut found: Vec<Record> = names.into_iter().take(count).filter_map(|name| {
        let file = base.join(&name).join(policy_text("record"));
        let mut text = String::new();
        fs::File::open(file).ok()?.take(limit.saturating_add(1)).read_to_string(&mut text).ok()?;
        if text.len() as u64 > limit { return None; }
        RECORD.validate_json(&text).ok()?;
        let mut record = parse(&serde_json::from_str(&text).ok()?, base.join(&name))?;
        let withdrawal = marker_of(&base.join(&name), "withdrawal");
        record.withdrawn = withdrawal_holds(&record, &withdrawal).then(|| withdrawal["reason"].as_str().unwrap_or_default().to_owned());
        record.promoted = record.withdrawn.is_none() && promotion_holds(&record, &marker_of(&base.join(&name), "promotion"));
        (record.target == target).then_some(record)
    }).collect();
    found.sort_by(|left, right| right.published_ms.cmp(&left.published_ms).then_with(|| left.sha256.cmp(&right.sha256)));
    found
}

/// 🧮️ The upgrade rule (`Upgrade` of the schema, `UpgradeCase` of the fixture): of the promoted records that are not withdrawn and not older than the maximum age the newest wins; the installed binary is current when it has that sha256, a binary that a withdrawn record names is staged over, else it is current when it has that source digest; else the baseline is the publication time of the record that names the installed sha256, else the modification time of the installed file, and a newest record not after the baseline is current.
pub fn upgrade(records: &[Record], installed: &Installed, now: u64) -> Upgrade {
    let age = policy_number("maximumAgeMilliseconds");
    let mut held: Vec<&Record> = records.iter().filter(|record| record.promoted && record.withdrawn.is_none() && now.saturating_sub(record.published_ms) <= age).collect();
    held.sort_by(|left, right| right.published_ms.cmp(&left.published_ms).then_with(|| left.sha256.cmp(&right.sha256)));
    let Some(top) = held.first() else { return Upgrade::Absent };
    if installed.sha256.as_deref() == Some(&top.sha256) { return Upgrade::Current; }
    if records.iter().any(|record| record.withdrawn.is_some() && installed.sha256.as_deref() == Some(&record.sha256)) { return Upgrade::Stage(top.sha256.clone()); }
    if top.source_digest.is_some() && installed.source_digest == top.source_digest {
        let named = records.iter().find(|record| installed.sha256.as_deref() == Some(&record.sha256));
        let superseded = named.is_some_and(|record| record.publisher == top.publisher && record.source_digest == top.source_digest && top.published_ms > record.published_ms);
        return if superseded { Upgrade::Stage(top.sha256.clone()) } else { Upgrade::Current };
    }
    let baseline = records.iter().find(|record| installed.sha256.as_deref() == Some(&record.sha256)).map(|record| record.published_ms).or(installed.mtime_ms).unwrap_or(0);
    if top.published_ms <= baseline { Upgrade::Current } else { Upgrade::Stage(top.sha256.clone()) }
}

/// 🧯️ Why a running native daemon does not hand over to a newer published binary yet (`Hold` of the schema, twin of `nativeUpgradeHoldV1`): `rebaseline` (a marker in force younger than `rebaselineHoldMaximumMilliseconds`, `rebaseline_age_ms`), `dwell` or `quiet`, in this order; `None` lets the takeover proceed.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `hold`
pub fn upgrade_hold(uptime_ms: u64, top_published_ms: u64, rebaseline_age_ms: Option<u64>, now: u64) -> Option<&'static str> {
    if rebaseline_age_ms.is_some_and(|age| age < policy_number("rebaselineHoldMaximumMilliseconds")) { return Some("rebaseline"); }
    if uptime_ms < policy_number("takeoverDwellMilliseconds") { return Some("dwell"); }
    if now.saturating_sub(top_published_ms) < policy_number("takeoverQuietMilliseconds") { return Some("quiet"); }
    None
}

/// 🐢️ How long a running daemon has run and how long its worktree is in a rebaseline that is not resynced (`None` without one), as the takeover hold and the promotion need it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold { pub uptime_ms: u64, pub rebaseline_age_ms: Option<u64> }

/// 🔎️ How long the worktree is in a receive-only rebaseline that is not yet resynced (twin of `rebaselineAgeV1`): the milliseconds since the modification time of `.cache/f/boot/rebaseline.json` (never negative), `None` when none is in force.
pub fn rebaseline_age(worktree: &Path, now: u64) -> Option<u64> {
    let boot = worktree.join(".cache/f/boot");
    if boot.join("resynced.json").exists() { return None; }
    let marked = fs::metadata(boot.join("rebaseline.json")).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    Some(now.saturating_sub(marked))
}

/// 🏅️ Whether a running native daemon promotes the record it runs (`Verification` of the schema, twin of `nativePromotionDueV1`): not promoted yet, the binary it runs, healthy, no rebaseline in force and a run of at least `promotionDwellMilliseconds`.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `verify`
pub fn promotion_due(uptime_ms: u64, running: Option<&str>, sha256: &str, healthy: bool, promoted: bool, rebaseline_age_ms: Option<u64>) -> bool {
    !promoted && running == Some(sha256) && healthy && rebaseline_age_ms.is_none() && uptime_ms >= policy_number("promotionDwellMilliseconds")
}

/// 🚀️ The promotion of a fleet without a person (twin of `promoteVerifiedNativeV1`), run by a healthy daemon: the installed binary is the one that runs when its file is not younger than the start of the daemon (and, for a record that names sources, the daemon was built from them); its record is promoted by `flight` when `promotion_due` says so. `Ok(true)` when a marker was written.
pub fn promote_running(entry: &Path, store: &Path, target: &str, now: u64, hold: Hold, flight: &str) -> Result<bool, String> {
    let current = installed(entry);
    let started = now.saturating_sub(hold.uptime_ms);
    let Some(sha) = current.sha256.filter(|_| current.mtime_ms.is_some_and(|mtime| mtime <= started)) else { return Ok(false) };
    let Some(record) = records(store, target).into_iter().find(|record| record.sha256 == sha && record.withdrawn.is_none()) else { return Ok(false) };
    if let (Some(wanted), Some(built)) = (&record.source_digest, super::embedded_digest()) { if *wanted != built { return Ok(false); } }
    if !promotion_due(hold.uptime_ms, Some(&sha), &record.sha256, true, record.promoted, hold.rebaseline_age_ms) { return Ok(false); }
    promote(store, target, Some(&sha), flight, now)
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

/// 📤️ Publishes `file` as the binary of `target` without release members (an install publishes them with `publishNativeV1`): a directory with the record and the binary appears under its final name in one rename, so a reader never sees half of it; a binary the store already holds changes nothing; every record that `kept` does not keep is removed. The entry of the shipped updaters (`publish_bootstrap`) is written after the record, also for a record that exists already (so a store published before this layout gains it). Resolves to whether a record was written.
pub fn publish(store: &Path, target: &str, file: &Path, source_digest: Option<&str>, generation: Option<&str>, publisher: &str, now: u64) -> Result<bool, String> {
    if !valid_target(target) { return Err("invalid native publication target".to_owned()); }
    let bytes = fs::read(file).map_err(|error| format!("the binary cannot be read: {error}"))?;
    let sha = sha256_hex(&bytes);
    if bytes.is_empty() { return Err("the binary is empty".to_owned()); }
    let record = json!({"version": 1, "target": target, "sha256": sha, "bytes": bytes.len(), "sourceDigest": source_digest, "generation": generation, "publishedAtMs": now, "publisher": publisher});
    RECORD.validate_json(&record.to_string()).map_err(|error| format!("invalid native publication record: {error:?}"))?;
    if let Some(known) = records(store, target).into_iter().find(|record| record.sha256 == sha) { publish_bootstrap(store, &known).map_err(|error| format!("bootstrap entry: {error}"))?; return Ok(false); }
    if let Some(digest) = source_digest { if let Some(other) = records(store, target).into_iter().find(|record| record.source_digest.as_deref() == Some(digest)) { return Err(format!("the source digest {} already names the binary {} of {target} published by {}, not {}; the sources changed without their digest, build again / der Quellen-Digest {} benennt schon die Binärdatei {} von {target}, veröffentlicht von {}, nicht {}; die Quellen haben sich ohne ihren Digest geändert, neu bauen", &digest[..12], &other.sha256[..12], other.publisher, &sha[..12], &digest[..12], &other.sha256[..12], other.publisher, &sha[..12])); } }
    let base = parent(store, target);
    fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    let name = format!("{:0width$}-{}", now, &sha[..16], width = policy_number("timeDigits") as usize);
    let (temporary, last) = (base.join(format!(".{name}.{}.tmp", std::process::id())), base.join(&name));
    let _ = fs::remove_dir_all(&temporary);
    let written = (|| -> io::Result<()> {
        fs::create_dir_all(&temporary)?;
        fs::write(temporary.join(binary_name()), &bytes)?;
        super::mark(&temporary.join(binary_name()))?;
        fs::write(temporary.join(policy_text("record")), format!("{record}\n"))?;
        fs::rename(&temporary, &last)
    })();
    if let Err(error) = written { let _ = fs::remove_dir_all(&temporary); return Err(error.to_string()); }
    let held = records(store, target);
    let stay: Vec<String> = kept(&held, policy_number("keep") as usize).into_iter().map(|record| record.sha256.clone()).collect();
    for old in held.iter().filter(|record| !stay.contains(&record.sha256)) { let _ = fs::remove_dir_all(&old.directory); }
    if let Some(fresh) = held.iter().find(|record| record.sha256 == sha && stay.contains(&record.sha256)) { publish_bootstrap(store, fresh).map_err(|error| format!("bootstrap entry: {error}"))?; }
    Ok(true)
}

fn verify_payload(file: &Path, record: &Record) -> Result<(), String> {
    let file = fs::File::open(file).map_err(|error| error.to_string())?;
    let mut reader = file.take(record.bytes.saturating_add(1));
    let mut digest = Sha256::new();
    let mut buffer = [0; 65536];
    let mut size = 0u64;
    loop {
        let n = reader.read(&mut buffer).map_err(|error| error.to_string())?;
        if n == 0 { break; }
        size += n as u64;
        digest.update(&buffer[..n]);
    }
    if size != record.bytes || hex_lower(&digest.finalize()) != record.sha256 {
        return Err(format!("the published binary {} does not match its record", &record.sha256[..12]));
    }
    Ok(())
}

/// 🚚️ The upgrade of one machine: reads the records of the target, applies the rule and, when it says stage, checks the payload against its record (size and sha256), stages it (`stage`: fresh file, `check` must accept it, rename; the digest file names the sources it was built from, else the sha256) and refuses a binary whose self-check names other sources than its record. Resolves to the sha256 that was staged, `None` when nothing was due.
pub fn upgrade_from_store(entry: &Path, store: &Path, target: &str, now: u64, hold: Option<Hold>, check: &dyn Fn(&Path) -> Result<Option<String>, String>) -> Result<Option<String>, String> {
    if !valid_target(target) { return Err("invalid native publication target".to_owned()); }
    let held = records(store, target);
    let Upgrade::Stage(sha) = upgrade(&held, &installed(entry), now) else { return Ok(None) };
    let record = held.iter().find(|record| record.sha256 == sha).ok_or("the record vanished")?;
    if let Some(hold) = hold { if upgrade_hold(hold.uptime_ms, record.published_ms, hold.rebaseline_age_ms, now).is_some() { return Ok(None); } }
    let file = record.directory.join(binary_name());
    let length = fs::metadata(&file).map_err(|error| format!("the published binary cannot be read: {error}"))?.len();
    if length != record.bytes { return Err(format!("the published binary {} does not match its record", &sha[..12])); }
    let accept = |fresh: &Path| -> Result<(), String> {
        verify_payload(fresh, record)?;
        let digest = check(fresh)?;
        if let (Some(wanted), Some(found)) = (&record.source_digest, &digest) {
            if wanted != found {
                return Err(format!("self-check: the binary was built from {} and not from {} of its record", found.get(..12).unwrap_or(found), &wanted[..12]));
            }
        }
        verify_payload(fresh, record)
    };
    let source = record.source_digest.clone().unwrap_or_else(|| record.sha256.clone());
    stage(entry, &file, &source, &accept)?;
    Ok(Some(sha))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// ✋️ Where the declared holds of the fleet live below a checkout.
pub const HOLDS_FILE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json";

fn hold_origin(text: &str) -> bool { !text.is_empty() && text.len() <= 64 && text.starts_with(|first: char| first.is_ascii_alphanumeric()) && text.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) }

fn holds_of(text: &str) -> Option<serde_json::Map<String, Value>> {
    let value: Value = serde_json::from_str(text).ok().filter(|_| text.len() <= 65536)?;
    let file = value.as_object().filter(|file| file.keys().all(|key| ["$schema", "version", "holds"].contains(&key.as_str())) && file.get("version").and_then(Value::as_u64) == Some(1))?;
    let holds = file.get("holds")?.as_object()?;
    holds.iter().all(|(name, hold)| {
        ["self-reinstall", "fleet-host", "worker-status", "native"].contains(&name.as_str()) && hold.as_object().is_some_and(|hold| hold.len() == 2 && hold.get("reason").and_then(Value::as_str).is_some_and(|reason| ["daemon-freeze", "grant"].contains(&reason)) && hold.get("released").and_then(Value::as_array).is_some_and(|released| {
            released.len() <= 512 && released.iter().all(|origin| origin.as_str().is_some_and(hold_origin)) && released.iter().filter_map(Value::as_str).collect::<std::collections::BTreeSet<_>>().len() == released.len()
        }))
    }).then(|| holds.clone())
}

/// ⚖️ Whether an action is held on a machine, the twin of the entry's `holdVerdictV1` and of the build holds: `machine` and `file` are the texts of `machine.json` and of the hold file, `None` when there is none. Returns the verdict and its code.
pub fn hold_verdict(name: &str, explicit: bool, machine: Option<&str>, file: Option<&str>) -> (bool, &'static str) {
    if explicit { return (false, "explicit"); }
    let Some(machine) = machine else { return (false, "not-fleet") };
    let Some(file) = file else { return (true, "file-missing") };
    let Some(holds) = holds_of(file) else { return (true, "file-invalid") };
    let Some(hold) = holds.get(name) else { return (false, "not-declared") };
    let origin = serde_json::from_str::<Value>(machine).ok().and_then(|value| value["originId"].as_str().map(str::to_owned)).filter(|origin| hold_origin(origin));
    let Some(origin) = origin else { return (true, "origin-unknown") };
    if hold["released"].as_array().is_some_and(|released| released.iter().any(|row| row.as_str() == Some(origin.as_str()))) { (false, "released") } else { (true, "held") }
}

/// 🛑️ Whether the `native` hold of the checkout at `worktree` stops this machine from promoting or adopting a published binary by itself.
pub fn native_release_held(worktree: &Path) -> bool {
    let read = |path: PathBuf| match fs::read_to_string(path) { Ok(text) => Some(text), Err(error) if error.kind() == io::ErrorKind::NotFound => None, Err(_) => Some(String::new()) };
    hold_verdict("native", false, read(worktree.join(".cache").join("f").join("machine.json")).as_deref(), read(worktree.join(HOLDS_FILE)).as_deref()).0
}
