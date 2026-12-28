from collections import OrderedDict
from pathlib import Path
from sys import argv

root, output = map(Path, argv[1:])
kit = next(root.glob("✏*/🔌*/🏭*/🗿*/🧊*/🏅*/🔖*/🪆*/✳*/✏*/🧰*/🦀*"))
source = kit.read_text()
start = source.index("static CATALOG_DECODES:")
finish = source.index("/// 🔎️ One machine, by catalog", start)
shared = next(root.glob("🧰*/🔨*/🌱*value/📝*shared-utf8/🦀*")).read_text()
identity_start = shared.index("    pub fn from_funded_arc")
identity_end = shared.index("    pub fn admission_demand", identity_start)

expected = OrderedDict()
for key in ("wood", "metal", "wood", "metal"):
    expected[key] = expected.pop(key, len(expected))
assert dict(expected) == {"wood": 0, "metal": 1}

(output / "workshop-memo.rs").write_text(r'''
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
#[derive(Clone, Default)]
pub struct SharedUtf8(Option<Arc<String>>, u64);
impl SharedUtf8 {
''' + shared[identity_start:identity_end] + r'''
    fn as_str(&self) -> &str { self.0.as_ref().map_or("", |text| text.as_str()) }
}
pub struct MachineCatalogs(String);
impl MachineCatalogs {
    fn catalog_id(&self) -> &str { &self.0 }
}
fn workshop_catalog_bytes(units: &[SharedUtf8]) -> Option<usize> {
    (units.len() < 128).then_some(units.len())
}
fn contributed_machine_catalogs(s: &str) -> Vec<MachineCatalogs> {
    vec![MachineCatalogs(s.to_owned())]
}
''' + source[start:finish] + r'''
#[test]
fn alternating_rosters_keep_distinct_shared_results() {
    use std::sync::Arc;
    let wood = [SharedUtf8::from_funded_arc(Arc::new("wood".to_owned()))];
    let metal = [SharedUtf8::from_funded_arc(Arc::new("metal".to_owned()))];
    let a = installed_catalogs(&wood);
    let b = installed_catalogs(&metal);
    assert_eq!(a[0].catalog_id(), "wood");
    assert_eq!(b[0].catalog_id(), "metal");
    assert!(Arc::ptr_eq(&a, &installed_catalogs(&wood)));
    assert!(Arc::ptr_eq(&b, &installed_catalogs(&metal)));
    assert_eq!(catalog_decodes(), 2);
    assert_eq!(Arc::strong_count(wood[0].0.as_ref().unwrap()), 1);
    assert_eq!(Arc::strong_count(metal[0].0.as_ref().unwrap()), 1);
    let wood_lease = wood[0].clone();
    assert_eq!(wood[0].lease_id(), wood_lease.lease_id());
    assert_ne!(wood[0].lease_id(), metal[0].lease_id());
    let third = [SharedUtf8::from_funded_arc(Arc::new("concrete".to_owned()))];
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8).map(|_| scope.spawn(|| installed_catalogs(&third))).collect();
        let results: Vec<_> = workers.into_iter().map(|worker| worker.join().unwrap()).collect();
        assert!(results.iter().all(|other| Arc::ptr_eq(&results[0], other)));
    });
    assert_eq!(catalog_decodes(), 3);
    for name in ["glass", "fibres", "stone", "foam"] {
        installed_catalogs(&[SharedUtf8::from_funded_arc(Arc::new(name.to_owned()))]);
    }
    assert!(!Arc::ptr_eq(&a, &installed_catalogs(&wood)));

}
''')
