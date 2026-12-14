//! 🧮️ The pure parts of the proof of a manifest: the digests of its live rows, the proof table of a pass, the ledger of the refolds.
//! @see ../⚙️engine/🧾️proof/🦀️.rs

use semio_framework_replica_journal::{event::{Cursor, Entry, Operation}, hlc};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, io::{BufRead, Write}, path::Path};

/// 🧾️ The marker of a refold in progress, relative to the worktree: `{"phase": "clear"}` until the manifest and the cursors were dropped and saved, then `{"phase": "fold"}` until every origin was read to its head again.
pub const REFOLD_FILE: &str = ".cache/f/boot/refold.json";

/// 🧾️ The ledger of the proofs and refolds of this worktree: how many refolds were tried and the rows of the last completed one. It makes a refold never loop and says what a restart already knows.
pub const LEDGER_FILE: &str = ".cache/f/boot/proof.json";

/// 🧾️ The table of a proof in progress (path hash, live flag, hlc), kept so that a kill resumes the read where it was.
pub const TABLE_FILE: &str = ".cache/f/boot/proof.tbl";

/// 🧾️ The memo of the state that carries the proof of the rows it covers.
pub const PROOF_MEMO: &str = "manifest-proof";

pub const TABLE_SAVE_MILLISECONDS: u64 = 60_000;
pub const NAMED_LIMIT: usize = 20_000;
pub const REFOLD_SHARE_PER_MILLE: u64 = 1;
pub const EXAMPLES: usize = 20;
pub const STAGGER_MILLISECONDS: u64 = 300_000;
pub const REFOLD_ATTEMPTS: u64 = 2;

pub fn mix(path: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in path.bytes() { hash ^= u64::from(byte); hash = hash.wrapping_mul(0x0100_0000_01b3); }
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
    hash ^ (hash >> 33)
}

/// 🪨️ Whether a path counts in the rows and the digest of a manifest. The sealed index realm does not, and neither does anything below `.git/objects`: each machine absorbs the objects its own packs hold and a restart then drops their rows, so counting them would make equal replicas differ.
pub fn proof_row(path: &str) -> bool { !path.starts_with(".git/objects/") && !semio_framework_replica_git::index_realm(path) }

/// 🧾️ The number and the order-independent digest of the live shared paths given: the proof that a save carries what it claims, the digest of the attestation (`manifestDigest`) and the digest the proof pass compares.
pub fn rows_proof<'a>(paths: impl Iterator<Item = &'a str>) -> (u64, String) {
    let (mut count, mut digest) = (0u64, 0u64);
    for path in paths { count += 1; digest ^= mix(path); }
    (count, format!("{digest:016x}"))
}

pub fn after(left: Cursor, right: Cursor) -> bool { (left.segment, left.bytes) >= (right.segment, right.bytes) }

/// ⚖️ How far the manifest of one replica stands from the plain fold of the journals (`manifestJudged` of the attestation, schema `Judged`): `missing` live shared paths of the journals that its local verdicts (held publishers, refused retired puts, stale puts, quarantined deletes, lineage) keep out, `extra` live paths of the manifest that the journals have deleted, and the xor of the path hashes of both. `rows + missing - extra` and `digest ^ judged` are equal on every replica at equal cursors, whatever each one judged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Judgement { pub missing: u64, pub extra: u64, pub digest: String }

/// ⚖️ The newest event per path that a local verdict kept out of the manifest (hlc and liveness), so the plain fold of the journals can be told from the manifest without reading them again.
#[derive(Clone, Debug, Default)]
pub struct Judged { heads: HashMap<String, (String, bool)> }

impl Judged {
    /// ⚖️ Notes an event that was kept out of the manifest; rows below `.git/objects` and the sealed index realm never count.
    pub fn keep(&mut self, path: &str, hlc_text: &str, live: bool) {
        if !proof_row(path) { return; }
        if hlc::wins(hlc_text, self.heads.get(path).map(|(held, _)| held.as_str())) { self.heads.insert(path.to_owned(), (hlc_text.to_owned(), live)); }
    }

    /// ⚖️ Forgets every verdict: the manifest was rebuilt from the journals.
    pub fn clear(&mut self) { self.heads.clear(); }

    /// ⚖️ The standing of `manifest` against the plain fold: a kept event decides only while it is newer than the head of its path, and only for paths `counts` accepts (the shared rule of this replica).
    pub fn judgement(&self, manifest: &HashMap<String, Entry>, counts: &dyn Fn(&str) -> bool) -> Judgement {
        let (mut missing, mut extra, mut digest) = (0u64, 0u64, 0u64);
        for (path, (held, live)) in &self.heads {
            let head = manifest.get(path);
            if !hlc::wins(held, head.map(|entry| entry.hlc.as_str())) || !counts(path) { continue; }
            let stands = head.is_some_and(|entry| !matches!(entry.operation, Operation::Delete));
            if *live == stands { continue; }
            if *live { missing += 1; } else { extra += 1; }
            digest ^= mix(path);
        }
        Judgement { missing, extra, digest: format!("{digest:016x}") }
    }
}

/// 🔬️ A proof in progress: the events of every origin up to the cursors of the load folded into a table of path hash to hlc and liveness; nothing of the manifest is touched.
pub struct Pass {
    pub target: BTreeMap<String, Cursor>,
    pub at: BTreeMap<String, Cursor>,
    pub table: HashMap<u64, (String, bool)>,
    pub loaded: HashSet<u64>,
    pub rows: u64,
    pub digest: String,
    pub saved_ms: u64,
    pub naming: Option<Naming>,
}

/// 🔬️ The second slice of a proof that found a difference: the paths behind the differing hashes, read again from the journals, to be explained one by one.
pub struct Naming { pub needles: HashSet<u64>, pub found: BTreeMap<String, Entry>, pub at: BTreeMap<String, Cursor>, pub extra: Vec<String>, pub journal_rows: u64, pub manifest_rows: u64, pub missing: u64 }

impl Pass {
    pub fn take(&mut self, path: &str, hlc_text: &str, live: bool) {
        if !proof_row(path) { return; }
        let key = mix(path);
        if hlc::wins(hlc_text, self.table.get(&key).map(|(held, _)| held.as_str())) { self.table.insert(key, (hlc_text.to_owned(), live)); }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger { pub attempts: u64, pub completed: Option<(u64, String)> }

/// 📒️ Reads the ledger at `path`; a missing or unreadable file is the empty ledger.
pub fn read_ledger(path: &Path) -> Ledger {
    let Some(value) = fs::read_to_string(path).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()) else { return Ledger::default() };
    Ledger { attempts: value["attempts"].as_u64().unwrap_or(0), completed: value["completed"]["rows"].as_u64().zip(value["completed"]["digest"].as_str().map(str::to_owned)) }
}

/// 📒️ Writes the ledger at `path` atomically; the empty ledger removes the file.
pub fn write_ledger(path: &Path, ledger: &Ledger) -> std::io::Result<()> {
    if *ledger == Ledger::default() { let _ = fs::remove_file(path); return Ok(()); }
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, json!({"version": 1, "attempts": ledger.attempts, "completed": ledger.completed.as_ref().map(|(rows, digest)| json!({"rows": rows, "digest": digest}))}).to_string())?;
    fs::rename(&temp, path)
}

/// 🧮️ The rows, their digest and the digest of their heads in one pass over the rows (path, hlc): equal to `rows_proof` and `heads_proof` of the same rows, without judging every path twice.
pub fn rows_heads_proof<'a>(rows: impl Iterator<Item = (&'a str, &'a str)>) -> ((u64, String), String) {
    let (mut count, mut digest, mut heads) = (0u64, 0u64, 0u64);
    for (path, hlc) in rows { count += 1; digest ^= mix(path); heads ^= mix(&format!("{path}\0{hlc}")); }
    ((count, format!("{digest:016x}")), format!("{heads:016x}"))
}

/// 🧮️ The order-independent digest of the live shared paths with the hlc of their heads (`manifestHeads`).
pub fn heads_proof<'a>(rows: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    format!("{:016x}", rows.fold(0u64, |digest, (path, hlc)| digest ^ mix(&format!("{path}\0{hlc}"))))
}

/// 🧾️ Reads the table of a proof in progress, only when its cursors lie within `target`.
pub fn resume_table(path: &Path, target: &BTreeMap<String, Cursor>) -> Option<(BTreeMap<String, Cursor>, HashMap<u64, (String, bool)>)> {
    let file = fs::File::open(path).ok()?;
    let mut lines = std::io::BufReader::new(file).lines();
    let head: Value = serde_json::from_str(&lines.next()?.ok()?).ok()?;
    let at: BTreeMap<String, Cursor> = head["at"].as_object()?.iter().filter_map(|(origin, cursor)| Some((origin.clone(), Cursor { segment: cursor["segment"].as_u64()?, bytes: cursor["bytes"].as_u64()? }))).collect();
    if at.iter().any(|(origin, cursor)| !target.get(origin).is_some_and(|target| after(*target, *cursor))) { return None; }
    let mut table = HashMap::new();
    for line in lines {
        let line = line.ok()?;
        let mut parts = line.splitn(3, ' ');
        let (key, live, hlc_text) = (u64::from_str_radix(parts.next()?, 16).ok()?, parts.next()?, parts.next()?);
        table.insert(key, (hlc_text.to_owned(), live == "1"));
    }
    Some((at, table))
}

/// 🧾️ Saves the table of a pass atomically; a failed write leaves the earlier table.
pub fn save_table(path: &Path, pass: &Pass) {
    let Some(parent) = path.parent() else { return };
    let _ = fs::create_dir_all(parent);
    let temp = path.with_extension("tbl.tmp");
    let Ok(file) = fs::File::create(&temp) else { return };
    let mut out = std::io::BufWriter::new(file);
    let at: serde_json::Map<String, Value> = pass.at.iter().map(|(origin, cursor)| (origin.clone(), json!({"segment": cursor.segment, "bytes": cursor.bytes}))).collect();
    let written = writeln!(out, "{}", json!({"version": 1, "at": at})).and_then(|_| pass.table.iter().try_for_each(|(key, (hlc_text, live))| writeln!(out, "{key:016x} {} {hlc_text}", u8::from(*live)))).and_then(|_| out.flush());
    drop(out);
    if written.is_ok() { let _ = fs::rename(&temp, path); } else { let _ = fs::remove_file(&temp); }
}

/// 🔬️ Sorts the rows named by a proof pass: a delete, a row refused by the rules of this machine (`refused`) and a row of a held publisher are explained and counted per reason; the others are lost.
pub fn classify(judged: Vec<(String, Entry, bool)>, own: &str, held: &dyn Fn(&str) -> bool, audited: &dyn Fn(&str, &str) -> bool) -> (BTreeMap<String, u64>, Vec<(String, Entry)>) {
    let (mut explained, mut lost) = (BTreeMap::new(), Vec::new());
    for (path, entry, refused) in judged {
        let origin = hlc::parse_hlc(&entry.hlc).map(|parsed| parsed.origin).unwrap_or_default();
        let reason = if matches!(entry.operation, Operation::Delete) { Some("deleted") } else if refused { Some("unshared") } else if origin != own && held(&origin) { Some("held") } else if audited(&path, &entry.hlc) { Some("audited") } else { None };
        match reason { Some(name) => *explained.entry(name.to_owned()).or_default() += 1, None => lost.push((path, entry)) }
    }
    (explained, lost)
}

/// 🔁️ Whether a proof that found `lost` rows (and `cannot_name` differences it could not name) refolds the manifest: more than a thousandth of the rows lost, or an unnamed difference.
pub fn needs_refold(lost: u64, cannot_name: bool, manifest_rows: u64, journal_rows: u64) -> bool { cannot_name || lost > (manifest_rows.max(journal_rows) * REFOLD_SHARE_PER_MILLE / 1_000).max(1) }

/// 🗒️ The (path, hlc) pairs a replica audited as kept out of its manifest (held stale puts, puts of a retired origin): such a row of the journals is explained by the local audit.
pub fn read_audit(path: &Path) -> HashSet<(String, String)> {
    let Ok(file) = fs::File::open(path) else { return HashSet::new() };
    std::io::BufReader::new(file).lines().map_while(Result::ok).filter_map(|line| { let row: Value = serde_json::from_str(&line).ok()?; Some((row["path"].as_str()?.to_owned(), row["hlc"].as_str()?.to_owned())) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_single_pass_proof_equals_the_rows_proof_and_the_heads_proof() {
        let rows = [("a/b.rs", "1-000000-x"), ("c.md", "2-000000-y"), ("d/e/f", "3-000001-x")];
        assert_eq!(rows_heads_proof(rows.iter().copied()), (rows_proof(rows.iter().map(|row| row.0)), heads_proof(rows.iter().copied())));
        assert_eq!(rows_heads_proof(std::iter::empty()), ((0, "0000000000000000".to_owned()), "0000000000000000".to_owned()));
    }
}
