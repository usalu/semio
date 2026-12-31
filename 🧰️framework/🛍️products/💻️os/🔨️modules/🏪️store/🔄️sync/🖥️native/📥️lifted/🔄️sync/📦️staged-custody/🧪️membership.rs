use super::*;
use semio_framework_blob_folder::OwnedBlobSource;
use serde_json::Value;

#[derive(Clone, Copy)]
struct FixtureClaim<'a> { value: &'a Value, reference: StoredReference }
impl CatalogClaim for FixtureClaim<'_> {
    fn document(&self) -> &str { self.value["document"].as_str().unwrap() }
    fn port_document(&self) -> &str { self.document() }
    fn actor_generation(&self) -> u64 { self.value["generation"].as_u64().unwrap() }
    fn port_actor_generation(&self) -> u64 { self.actor_generation() }
    fn plugin(&self) -> &str { self.value["plugin"].as_str().unwrap() }
    fn port_plugin(&self) -> &str { self.plugin() }
    fn instance(&self) -> u32 { self.value["instance"].as_u64().unwrap() as u32 }
    fn port_instance(&self) -> u32 { self.instance() }
    fn pick(&self) -> &str { self.value["pick"].as_str().unwrap() }
    fn operation(&self) -> u64 { self.value["operation"].as_u64().unwrap() }
    fn operation_generation(&self) -> u64 { self.value["operation_generation"].as_u64().unwrap() }
    fn reference(&self) -> StoredReference { self.reference }
}

#[test]
fn scoped_roster_and_real_private_root_match_the_shared_fixture() {
    let rows: Value = serde_json::from_str(include_str!("🧪️membership.json")).unwrap();
    let parent = std::env::temp_dir().join(format!("semio-roster-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    for row in rows.as_array().unwrap() {
        let input = &row["scope"];
        let scope = CatalogSourceScope { document: input["document"].as_str().unwrap().into(), generation: input["generation"].as_u64().unwrap(), plugin: input["plugin"].as_str().unwrap().into(), instance: input["instance"].as_u64().unwrap() as u32, pick: input["pick"].as_str().unwrap().into(), operation: input["operation"].as_u64().unwrap(), operation_generation: input["operation_generation"].as_u64().unwrap() };
        let source = OwnedBlobSource::create(&parent).unwrap();
        let actual = source.write(b"x").unwrap();
        let file = ByteReference { root: if row["present"].as_bool().unwrap() { actual } else { [7;32] }, byte_size: 1 };
        let allowed = if row["allowed"].as_bool().unwrap() { file } else { ByteReference { root: [8;32], byte_size: 1 } };
        let mut custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
        custody.admit(scope.clone(), source, vec![StoredReference::Bytes(allowed)]).unwrap();
        let claim = FixtureClaim { value: &row["claim"], reference: StoredReference::Bytes(file) };
        let mut search = custody.search_reference(&scope, claim);
        let mut present = false;
        for _ in 0..10000 {
            let demand = search.next_demand();
            assert!(demand.copy_bytes >= 4 * 64 && demand.work >= 4 * 64);
            match search.step() {
                CatalogRosterStep::Progress => {}
                CatalogRosterStep::Missing => break,
                CatalogRosterStep::Match(probe) => { present = probe.check_on_worker().unwrap().is_some(); break; }
            }
        }
        assert_eq!(present, row["expect"].as_bool().unwrap(), "{}", row["name"]);
    }
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn authorized_tree_is_fully_checked_and_durable_before_receipt() {
    use semio_framework_blob_folder::{BlobError, BlobFolder, BlobRead};
    use semio_framework_replication_mutation::ByteTreeWriter;
    let rows: Value = serde_json::from_str(include_str!("🧪️tree-secure.json")).unwrap();
    let parent = std::env::temp_dir().join(format!("semio-secure-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    for row in rows.as_array().unwrap() {
        let source = OwnedBlobSource::create(&parent).unwrap();
        let mut blobs = Vec::new();
        let mut sink = |hash: [u8;32], bytes: Vec<u8>| { assert_eq!(hash, *blake3::hash(&bytes).as_bytes()); blobs.push((hash, bytes)); };
        let mut writer = ByteTreeWriter::default();
        writer.push(&vec![0x55; 65537], &mut sink).unwrap();
        let mut file = writer.finish(&mut sink).unwrap();
        if !row["valid_tree"].as_bool().unwrap() { file.root = source.write(b"bad").unwrap(); }
        for (hash, bytes) in &blobs {
            if !row["root_present"].as_bool().unwrap() && *hash == file.root { continue; }
            if !row["children_present"].as_bool().unwrap() && *hash != file.root { continue; }
            assert_eq!(source.write(bytes).unwrap(), *hash);
        }
        let scope = CatalogSourceScope { document: "doc".into(), generation: 3, plugin: "plugin".into(), instance: 4, pick: "pick".into(), operation: 5, operation_generation: 6 };
        let allowed = if row["authorized"].as_bool().unwrap() { file } else { ByteReference { root: [9;32], byte_size: file.byte_size } };
        let mut custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
        custody.admit(scope.clone(), source, vec![StoredReference::Bytes(allowed)]).unwrap();
        let fixture = serde_json::json!({"document":"doc","generation":3,"plugin":"plugin","instance":4,"pick":"pick","operation":5,"operation_generation":6});
        let mut search = custody.search_reference(&scope, FixtureClaim { value: &fixture, reference: StoredReference::Bytes(file) });
        let mut probe = None;
        for _ in 0..10000 { match search.step() { CatalogRosterStep::Progress => {}, CatalogRosterStep::Missing => break, CatalogRosterStep::Match(found) => { probe = Some(found); break; } } }
        let mut secure = false;
        if let Some(probe) = probe {
            if let Some(present) = probe.check_on_worker().unwrap() {
                let bounds = present.tree_bounds().unwrap();
                assert_eq!((bounds.frontier_links, bounds.distinct_links, bounds.blob_bytes), (2, 3, 65536));
                let destination_path = parent.join(row["name"].as_str().unwrap());
                let destination = if row["destination_writable"].as_bool().unwrap() { BlobFolder::at(&destination_path) } else {
                    std::fs::write(&destination_path, b"not a directory").unwrap(); BlobFolder::at(destination_path.join("blobs"))
                };
                if row["name"] == "secure-awaits-archive" {
                    let turns = std::cell::Cell::new(0);
                    assert!(matches!(present.secure_on_worker(&destination, &|| turns.get() > 0, &mut |_| turns.set(turns.get() + 1)), Err(BlobError::Cancelled)));
                    assert_eq!(turns.get(), 1);
                }
                let mut events = Vec::new();
                let result = present.secure_on_worker(&destination, &|| row["cancelled"].as_bool().unwrap(), &mut |event| events.push(event));
                secure = result.is_ok();
                if let Ok(receipt) = result {
                    assert!(receipt.matches_destination(&destination));
                    assert!(!receipt.matches_destination(&BlobFolder::at(&destination_path)));
                    assert_eq!(receipt.reference(), file);
                    assert!(events.last().is_some_and(|event| event.completed == event.total));
                    for (hash, bytes) in &blobs { assert_eq!(destination.read(hash).unwrap(), BlobRead::Present(bytes.clone())); }
                } else if row["cancelled"].as_bool().unwrap() {
                    assert!(matches!(present.secure_on_worker(&destination, &|| true, &mut |_| {}), Err(BlobError::Cancelled)));
                    assert!(present.secure_on_worker(&destination, &|| false, &mut |_| {}).is_ok());
                }
            }
        }
        assert_eq!(secure, row["secure"].as_bool().unwrap(), "{}", row["name"]);
    }
    std::fs::remove_dir_all(parent).unwrap();
}
