mod stub {
    #[derive(Clone, Debug, PartialEq, Eq)] pub enum Operation { Put { sha256: String, bytes: u64, executable: bool }, Delete, Link { target: String } }
    #[derive(Clone, Debug, PartialEq, Eq)] pub struct Entry { pub hlc: String, pub operation: Operation }
    #[derive(Clone, Debug)] pub struct Event { pub hlc: String, pub path: String, pub operation: Operation, pub base: Option<String> }
    impl Event { pub fn entry(&self) -> Entry { Entry { hlc: self.hlc.clone(), operation: self.operation.clone() } } }
}
mod lineage { include!("lineage.rs.txt"); }
use lineage::*; use stub::*; use std::collections::HashMap;
fn put(hlc: &str, sha: &str, base: Option<&str>) -> Event { Event { hlc: hlc.into(), path: "x".into(), operation: Operation::Put { sha256: sha.into(), bytes: 1, executable: false }, base: base.map(str::to_owned) } }
#[test] fn blind_put_of_the_base_is_stale_and_derived_put_is_not() {
    let mut l = Lineage::default(); let mut manifest = HashMap::new(); let mut bases = HashMap::new();
    let (kept, dropped) = admit(&mut l, &manifest, &bases, vec![put("0001-0-a", "v1", None), put("0002-0-a", "v2", Some("v1"))]);
    assert_eq!((kept.len(), dropped.len()), (2, 0));
    for e in &kept { manifest.insert(e.path.clone(), e.entry()); bases.insert(e.path.clone(), e.base.clone().unwrap_or_default()); }
    let (kept, dropped) = admit(&mut l, &manifest, &bases, vec![put("0003-0-c", "v1", None)]);
    assert_eq!((kept.len(), dropped.len()), (0, 1), "blind put of the ancestor");
    let (kept, _) = admit(&mut l, &manifest, &bases, vec![put("0004-0-a", "v1", Some("v2"))]);
    assert_eq!(kept.len(), 1, "a revert derived from the current version");
    let (kept, _) = admit(&mut l, &manifest, &bases, vec![put("0005-0-c", "other", None)]);
    assert_eq!(kept.len(), 1, "new concurrent content");
}
#[test] fn an_ancestor_further_back_is_known_through_the_lineage() {
    let mut l = Lineage::default(); let mut manifest = HashMap::new(); let mut bases = HashMap::new();
    let (kept, _) = admit(&mut l, &manifest, &bases, vec![put("1-0-a", "v1", None), put("2-0-a", "v2", Some("v1")), put("3-0-a", "v3", Some("v2"))]);
    for e in &kept { manifest.insert(e.path.clone(), e.entry()); bases.insert(e.path.clone(), e.base.clone().unwrap_or_default()); }
    let (_, dropped) = admit(&mut l, &manifest, &bases, vec![put("4-0-m", "v1", None)]);
    assert_eq!(dropped.len(), 1);
}
