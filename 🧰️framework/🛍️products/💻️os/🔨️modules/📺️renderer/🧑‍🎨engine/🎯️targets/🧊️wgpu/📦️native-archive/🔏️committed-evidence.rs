//! 🔏 Compares an independently held committed frontier with a proposed roster.
use std::collections::BTreeSet;

/// 🏷️ Distinguishes typed references that may share the same content hash.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RootKind { File, Image }
/// 🌳 One typed content root and its committed byte extent.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Root { pub kind: RootKind, pub hash: [u8; 32], pub bytes: u64 }
/// 🪆 One exact member and ownership edge in the committed closure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Member {
    pub ordinal: u32, pub artifact: String, pub kind: String, pub standard: String, pub subset: String,
    pub parent: String, pub parent_kind: String, pub parent_standard: String, pub parent_subset: String,
    pub slot: String, pub child: String, pub roots: Vec<Root>,
}
/// 📸 A committed revision and complete per-owner typed root roster.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Snapshot { pub revision: [u8; 32], pub parent: Vec<Root>, pub members: Vec<Member> }

fn roots_match(trusted: &[Root], claimed: &[Root]) -> bool {
    if trusted.len() != claimed.len() || trusted.len() > 1024 { return false; }
    let left: BTreeSet<_> = trusted.iter().collect();
    let right: BTreeSet<_> = claimed.iter().collect();
    left.len() == trusted.len() && right.len() == claimed.len()
        && trusted.iter().map(|root| (root.kind, root.hash)).collect::<BTreeSet<_>>().len() == trusted.len()
        && claimed.iter().map(|root| (root.kind, root.hash)).collect::<BTreeSet<_>>().len() == claimed.len() && left == right
}

/// 🔍 Compares a trusted frontier with a candidate while its owner reports it current.
///
/// The trusted argument must come from an independent committed Store owner. This function
/// cannot create that authority, hold its lifetime, or authorize byte access after returning.
pub fn verify(trusted: &Snapshot, claimed: &Snapshot, mut current: impl FnMut() -> bool) -> bool {
    if !current() || trusted.revision != claimed.revision || trusted.members.len() != claimed.members.len()
        || trusted.members.len() > 1024 || !roots_match(&trusted.parent, &claimed.parent) { return false; }
    let mut ordinals = BTreeSet::new();
    let mut count = trusted.parent.len();
    for (left, right) in trusted.members.iter().zip(&claimed.members) {
        count = match count.checked_add(left.roots.len()) { Some(count) if count <= 1024 => count, _ => return false };
        if !current() || !ordinals.insert(left.ordinal) || left.ordinal != right.ordinal
            || left.artifact != right.artifact || left.kind != right.kind || left.standard != right.standard || left.subset != right.subset
            || left.parent != right.parent || left.parent_kind != right.parent_kind || left.parent_standard != right.parent_standard
            || left.parent_subset != right.parent_subset || left.slot != right.slot || left.child != right.child
            || !roots_match(&left.roots, &right.roots) { return false; }
    }
    current()
}

#[cfg(test)]
mod tests {
use super::*;
fn root() -> Root { Root { kind: RootKind::File, hash: [1;32], bytes: 17 } }
fn record() -> Snapshot { Snapshot { revision: [2;32], parent: vec![root()], members: vec![Member { ordinal: 0, artifact: "child".into(), kind: "block".into(), standard: "1".into(), subset: "any".into(), parent: "parent".into(), parent_kind: "block".into(), parent_standard: "1".into(), parent_subset: "any".into(), slot: "parts".into(), child: "child".into(), roots: vec![root()] }] } }
#[test] fn shared_cases() {
 for line in include_str!(r#"🧪️committed-evidence.tsv"#).lines() {
  let (case, expected) = line.split_once("\t").unwrap(); let trusted=record(); let mut claimed=record();
  match case { "equal" | "stale" => (), "revision" => claimed.revision[0]=3, "member" => claimed.members[0].artifact="other".into(), "owner" => claimed.members[0].slot="other".into(), "root" => claimed.members[0].roots[0].hash[0]=3, "kind" => claimed.members[0].roots[0].kind=RootKind::Image, "extent" => claimed.members[0].roots[0].bytes+=1, "missing" => claimed.members.clear(), "extra" => claimed.members.push(claimed.members[0].clone()), "duplicate" => claimed.parent.push(root()), _ => panic!("unknown case") }
  assert_eq!(verify(&trusted, &claimed, || case != "stale"), expected == "true", "{case}");
 }
}

#[test] fn rejects_revocation_during_comparison() {
 let trusted = record(); let mut calls = 0;
 assert!(!verify(&trusted, &trusted, || { calls += 1; calls < 3 }));
 assert_eq!(calls, 3);
}
#[test] fn root_order_is_irrelevant_but_ambiguous_extents_are_rejected() {
 let mut trusted = record(); let mut other = root(); other.hash[0] = 4;
 trusted.parent.push(other); let mut claimed = trusted.clone(); claimed.parent.reverse();
 assert!(verify(&trusted, &claimed, || true));
 let mut conflicting = root(); conflicting.bytes += 1;
 trusted.parent.push(conflicting); claimed = trusted.clone();
 assert!(!verify(&trusted, &claimed, || true));
}

}
