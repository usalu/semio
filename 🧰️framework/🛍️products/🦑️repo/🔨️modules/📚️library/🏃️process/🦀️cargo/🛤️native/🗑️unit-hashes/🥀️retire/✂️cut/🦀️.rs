//! ✂️ Cut retention of the retire pass: the newest authenticated source cuts keep the unit entries compiled from them alive, so the moving workspace tree no longer decides about them. Twin of the TypeScript cut retention, judged by the same shared vectors.
//! @see ../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/✂️cut/🟦️.ts
//! @see ../../🧬️schema/🔣️.json `retire.cuts`

use super::Row;
use semio_framework_hash::sha256_hex;
use semio_framework_repo_remote_cache_staleness as staleness;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// ✂️ The authenticated source cut a unit entry was compiled from (`Entry.cut` of the unit cache schema).
#[derive(Debug, Clone)]
pub struct Cut { pub root: PathBuf, pub digest: String, pub published_ms: u64 }

/// 🧾️ What the retained cuts decide: the entry keys that are roots of the retention judge and their declarations without workspace sources.
#[derive(Debug, Default)]
pub struct Retained { pub roots: HashSet<String>, pub declarations: HashMap<String, staleness::Declaration> }

fn cuts(name: &str) -> &'static Value { &super::rule("cuts")[name] }
fn limit(name: &str) -> u64 { cuts(name).as_u64().expect("cut policy number") }

/// 🧾️ The cut an entry recorded; `None` for one that recorded none or whose record is malformed.
pub fn cut_of(value: &Value) -> Option<Cut> {
    let cut = value.get("cut")?;
    Some(Cut { root: PathBuf::from(cut.get("root")?.as_str()?), digest: cut.get("digest")?.as_str()?.to_owned(), published_ms: cut.get("publishedMs")?.as_f64()? as u64 })
}

/// 🔏️ Whether a cut is authentic and unexpired: published less than `maximumAgeMilliseconds` ago, rooted at the snapshot directory its digest names below `base`, its receipt (bounded to `maximumReceiptBytes`) names the same digest and the workspace as origin, and the rows file hashes to that digest.
pub fn valid(base: &Path, workspace: &str, cut: &Cut, now_ms: u64) -> bool {
    if now_ms.saturating_sub(cut.published_ms) >= limit("maximumAgeMilliseconds") { return false; }
    let Some(id) = cut.digest.get(..limit("idCharacters") as usize) else { return false };
    if cut.root != base.join(id) { return false; }
    let receipt_path = cut.root.join(text_of("receiptName"));
    if std::fs::metadata(&receipt_path).map_or(true, |meta| meta.len() > limit("maximumReceiptBytes")) { return false; }
    let Some(receipt) = std::fs::read_to_string(&receipt_path).ok().and_then(|body| serde_json::from_str::<Value>(&body).ok()) else { return false };
    if receipt["digest"].as_str() != Some(cut.digest.as_str()) || receipt["origin"].as_str() != Some(workspace) { return false; }
    std::fs::read(cut.root.join(text_of("rowsName"))).is_ok_and(|bytes| sha256_hex(&bytes) == cut.digest)
}

fn text_of(name: &str) -> &'static str { cuts(name).as_str().expect("cut policy word") }

/// 🧷️ Chooses what the newest authenticated cuts retain: of the entries that record a valid cut, those of the `retained` most recently published distinct cuts whose declared workspace sources all equal the files of that cut. Pure of the live tree: it reads only the cut directories.
pub fn retained(rows: &[Row], base: &Path, workspace: &str, now_ms: u64) -> Retained {
    let mut verdicts: HashMap<(PathBuf, String), bool> = HashMap::new();
    let mut candidates: Vec<(&Row, &Cut)> = Vec::new();
    for row in rows {
        let (Some(cut), Some(_)) = (row.cut.as_ref(), row.declaration.as_ref()) else { continue };
        if *verdicts.entry((cut.root.clone(), cut.digest.clone())).or_insert_with(|| valid(base, workspace, cut, now_ms)) { candidates.push((row, cut)); }
    }
    let mut newest: HashMap<&str, u64> = HashMap::new();
    for (_, cut) in &candidates { let at = newest.entry(cut.digest.as_str()).or_insert(0); *at = (*at).max(cut.published_ms); }
    let mut ranked: Vec<(&str, u64)> = newest.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));
    let kept: HashSet<&str> = ranked.into_iter().take(number_of("retained")).map(|(digest, _)| digest).collect();
    let mut found = Retained::default();
    for (row, cut) in candidates {
        if !kept.contains(cut.digest.as_str()) { continue; }
        let declaration = row.declaration.as_ref().expect("candidate declaration");
        let proved = declaration.sources.iter().all(|(path, sha256)| std::fs::read(cut.root.join(path)).is_ok_and(|bytes| &sha256_hex(&bytes) == sha256));
        if !proved { continue; }
        found.roots.insert(row.key.clone());
        found.declarations.insert(row.key.clone(), staleness::Declaration { sources: Vec::new(), ..declaration.clone() });
    }
    found
}

fn number_of(name: &str) -> usize { limit(name) as usize }
