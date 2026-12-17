//! 🧬️ The lineage of a path: every put names the version it was derived from, and a put that carries an older version of the path than the current one, without being derived from the current one, is a stale re-publication that neither publishes nor applies. Versions are ordered by derivation, never by wall clock or by the hlc, which only says when a machine published.
//! @see ../🧪️tests/🧫️fixtures/🧬️lineage.json

use crate::event::{Entry, Event, Kind, Operation};
use std::collections::{HashMap, VecDeque};

const DEPTH: usize = 64;

/// 🧬️ The versions each path has been superseded by, newest last, bounded per path.
#[derive(Default, Debug, Clone)]
pub struct Lineage { ancestors: HashMap<String, VecDeque<String>> }

impl Lineage {
    /// 📌️ Records that `sha256` is no longer the current version of `path`.
    pub fn supersede(&mut self, path: &str, sha256: &str) {
        let row = self.ancestors.entry(path.to_owned()).or_default();
        if row.iter().any(|each| each == sha256) { return; }
        if row.len() == DEPTH { row.pop_front(); }
        row.push_back(sha256.to_owned());
    }

    /// 🔗️ The versions `path` was superseded by, oldest first: the chain the relation of an inbound base to the applied version is read from.
    pub fn chain(&self, path: &str) -> Vec<String> { self.ancestors.get(path).map(|row| row.iter().cloned().collect()).unwrap_or_default() }

    pub fn knows(&self, path: &str, sha256: &str) -> bool { self.ancestors.get(path).is_some_and(|row| row.iter().any(|each| each == sha256)) }
}

/// 🚫️ Whether a put of `sha256` derived from `base` is a stale re-publication: the current version is another content, the put is not derived from it, and the content is the base of the current version or a version it superseded.
pub fn stale(lineage: &Lineage, path: &str, current: Option<&Entry>, current_base: Option<&str>, sha256: &str, base: Option<&str>) -> bool {
    let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = current else { return false };
    head != sha256 && base != Some(head.as_str()) && (current_base == Some(sha256) || lineage.knows(path, sha256))
}

/// 🪦️ Whether a put of `sha256` over a head that is a delete is a stale re-publication: its content is one the path held before (the lineage keeps the content a delete removed), it names no base, it is not from the origin that authored the delete and it carries no `reassert` marker. A put of new content or one derived from a base applies on top of the delete.
/// @see ../../🎣️tiers/🟦️.ts `deletedPutVerdictV1`
pub fn stale_over_delete(lineage: &Lineage, path: &str, sha256: &str, base: Option<&str>, authored_delete: bool, reassert: bool) -> bool {
    base.is_none() && !authored_delete && !reassert && lineage.knows(path, sha256)
}

/// 🧹️ The events of a batch that are not stale, in hlc order, and the lineage and the current versions advanced by every kept event. `manifest` and `bases` are the current state before the batch.
pub fn admit(lineage: &mut Lineage, manifest: &HashMap<String, Entry>, bases: &HashMap<String, String>, events: Vec<Event>) -> (Vec<Event>, Vec<Event>) {
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by(|left, right| events[*left].hlc.cmp(&events[*right].hlc));
    let mut now: HashMap<&str, (Option<Entry>, Option<String>)> = HashMap::new();
    let mut refused = vec![false; events.len()];
    for index in order {
        let event = &events[index];
        let path = event.path.as_str();
        let (current, current_base) = now.entry(path).or_insert_with(|| (manifest.get(path).cloned(), bases.get(path).cloned())).clone();
        match &event.operation {
            Operation::Put { sha256, .. } => {
                if current.as_ref().is_some_and(|entry| entry.hlc > event.hlc) { continue; }
                if !path.starts_with(".git/") && !path.starts_with(".cache/f/") && matches!(event.kind, Some(Kind::Reassert)) && current.as_ref().is_some_and(|entry| matches!(&entry.operation, Operation::Put { sha256: head, .. } if head != sha256)) { refused[index] = true; continue; }
                if stale(lineage, path, current.as_ref(), current_base.as_deref(), sha256, event.base.as_deref()) { refused[index] = true; continue; }
                if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = &current { if head != sha256 { lineage.supersede(path, head); } }
                if let Some(base) = &event.base { lineage.supersede(path, base); }
                now.insert(path, (Some(event.entry()), event.base.clone()));
            }
            Operation::Delete => { if let Some(Entry { operation: Operation::Put { sha256: head, .. }, .. }) = &current { lineage.supersede(path, head); } now.insert(path, (Some(event.entry()), None)); }
            _ => { now.insert(path, (Some(event.entry()), None)); }
        }
    }
    let (mut kept, mut dropped) = (Vec::new(), Vec::new());
    for (event, refuse) in events.into_iter().zip(refused) { if refuse { dropped.push(event); } else { kept.push(event); } }
    (kept, dropped)
}

/// 🧱️ How many admitted contents of a path the admission rule remembers (newest first); a base older than that is foreign.
pub const CHAIN: usize = 16;

/// 🪪️ One content event of one path as the admission rule sees it: `delete` and `sha256` (`None` for a delete), the content its author read (`base`, `None` for a create). `reassert` marks a daemon echo, which is never admitted over a different head content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmissionEvent { pub hlc: String, pub sha256: Option<String>, pub base: Option<String>, pub reassert: bool }

/// 🚦️ What the admission rule decides for one event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { Admitted, Noop, Echo, StaleBase, ForeignBase, NoBase }

impl Verdict {
    /// 🔤️ The word of the schema `AdmissionVerdict`.
    pub fn word(self) -> &'static str { match self { Verdict::Admitted => "admitted", Verdict::Noop => "noop", Verdict::Echo => "echo", Verdict::StaleBase => "stale-base", Verdict::ForeignBase => "foreign-base", Verdict::NoBase => "no-base" } }
}

/// 📒️ The decisions over the events of one path with the head and the chain they leave (newest first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admission { pub verdicts: Vec<(String, Verdict)>, pub head: Option<String>, pub chain: Vec<String> }

/// 🤝️ Compare-and-swap by ancestry as a pure function of the events of one path in hlc order (twin of `admitV1` in `../../🔁️replica/⚖️clash/🟦️.ts` and of the oracle `../../🔁️replica/⚖️clash/🧪️tests/🐍️.py`): an event is admitted when its `base` is the head, refused when it was written on an older content (`StaleBase`), on content outside the last 16 (`ForeignBase`) or on nothing over live content (`NoBase`); an event that leaves the content the head already has changes nothing. A refused event never moves the head.
/// @see ../../🔁️replica/⚖️clash/🧪️tests/🧫️fixtures/🔣️.json `admission`
pub fn admit_chain(events: &[AdmissionEvent]) -> Admission {
    let mut order: Vec<&AdmissionEvent> = events.iter().collect();
    order.sort_by(|left, right| left.hlc.cmp(&right.hlc));
    let (mut head, mut chain, mut verdicts): (Option<String>, Vec<String>, Vec<(String, Verdict)>) = (None, Vec::new(), Vec::new());
    for event in order {
        let verdict = if event.sha256 == head { Verdict::Noop }
            else if event.reassert && head.is_some() { Verdict::Echo }
            else if event.base == head {
                head = event.sha256.clone();
                if let Some(content) = &event.sha256 { chain.retain(|item| item != content); chain.insert(0, content.clone()); chain.truncate(CHAIN); }
                Verdict::Admitted
            }
            else if event.base.is_none() { Verdict::NoBase }
            else if event.base.as_ref().is_some_and(|base| chain.contains(base)) { Verdict::StaleBase }
            else { Verdict::ForeignBase };
        verdicts.push((event.hlc.clone(), verdict));
    }
    Admission { verdicts, head, chain }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Kind;

    fn put(hlc: &str, sha: &str, base: Option<&str>) -> Event { Event { hlc: hlc.into(), path: "x.txt".into(), operation: Operation::Put { sha256: sha.into(), bytes: 1, executable: false }, base: base.map(str::to_owned), kind: Some(Kind::File { executable: None }) } }
    fn delete(hlc: &str, base: &str) -> Event { Event { hlc: hlc.into(), path: "x.txt".into(), operation: Operation::Delete, base: Some(base.into()), kind: None } }

    #[test]
    fn reassert_cannot_replace_a_live_head_but_authored_rollback_can() {
        let mut echo = put("3000-000000-g1-a", "v1", Some("v2"));
        echo.kind = Some(Kind::Reassert);
        let events = vec![put("1000-000000-g1-a", "v1", None), put("2000-000000-g1-a", "v2", Some("v1")), echo, put("4000-000000-g1-a", "v1", Some("v2"))];
        let (kept, refused) = admit(&mut Lineage::default(), &HashMap::new(), &HashMap::new(), events);
        assert_eq!(kept.len(), 3);
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].hlc, "3000-000000-g1-a");
    }

    #[test]
    fn reassert_can_restore_after_a_delete_in_the_same_batch() {
        let mut restore = put("4000-000000-g1-a", "v1", None);
        restore.kind = Some(Kind::Reassert);
        let events = vec![put("1000-000000-g1-a", "v1", None), put("2000-000000-g1-a", "v2", Some("v1")), delete("3000-000000-g1-a", "v2"), restore];
        let (kept, refused) = admit(&mut Lineage::default(), &HashMap::new(), &HashMap::new(), events);
        assert_eq!((kept.len(), refused.len()), (4, 0));
    }

    #[test]
    fn a_delete_keeps_the_content_it_removed_so_a_blind_republication_is_stale() {
        let mut lineage = Lineage::default();
        let manifest: HashMap<String, Entry> = HashMap::new();
        let (kept, refused) = admit(&mut lineage, &manifest, &HashMap::new(), vec![put("1000-000000-g1-a", "v1", None), put("2000-000000-g1-a", "v2", Some("v1")), delete("3000-000000-g1-a", "v2")]);
        assert_eq!((kept.len(), refused.len()), (3, 0));
        assert!(lineage.knows("x.txt", "v1") && lineage.knows("x.txt", "v2"));
        assert!(stale_over_delete(&lineage, "x.txt", "v1", None, false, false));
        assert!(stale_over_delete(&lineage, "x.txt", "v2", None, false, false));
        assert!(!stale_over_delete(&lineage, "x.txt", "brand-new", None, false, false));
        assert!(!stale_over_delete(&lineage, "x.txt", "v1", Some("v2"), false, false));
        assert!(!stale_over_delete(&lineage, "x.txt", "v1", None, true, false));
        assert!(!stale_over_delete(&lineage, "x.txt", "v1", None, false, true));
    }

    #[test]
    fn the_admission_rule_matches_the_shared_vectors_in_any_listing_order() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🔁️replica/⚖️clash/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let text = |value: &serde_json::Value| value.as_str().map(str::to_owned);
        for vector in fixture["admission"].as_array().unwrap() {
            let events: Vec<AdmissionEvent> = vector["events"].as_array().unwrap().iter().map(|row| AdmissionEvent { hlc: text(&row["hlc"]).unwrap(), sha256: if row["operation"] == "put" { text(&row["sha256"]) } else { None }, base: text(&row["base"]), reassert: row["reassert"] == true }).collect();
            let mut reversed = events.clone();
            reversed.reverse();
            for listing in [events, reversed] {
                let found = admit_chain(&listing);
                let expected: Vec<(String, String)> = vector["verdicts"].as_array().unwrap().iter().map(|row| (text(&row["hlc"]).unwrap(), text(&row["verdict"]).unwrap())).collect();
                assert_eq!(found.verdicts.iter().map(|(hlc, verdict)| (hlc.clone(), verdict.word().to_owned())).collect::<Vec<_>>(), expected, "{}", vector["name"]);
                assert_eq!(found.head, text(&vector["head"]), "{}", vector["name"]);
                assert_eq!(found.chain, vector["chain"].as_array().unwrap().iter().map(|item| text(item).unwrap()).collect::<Vec<_>>(), "{}", vector["name"]);
            }
        }
    }
}
