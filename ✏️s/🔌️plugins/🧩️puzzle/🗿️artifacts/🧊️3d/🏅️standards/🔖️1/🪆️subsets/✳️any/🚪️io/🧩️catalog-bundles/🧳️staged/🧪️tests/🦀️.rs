//! 🧪️ Large staged ZIP catalog and rollback.

use super::*;
use std::{cell::RefCell, rc::Rc};
use semio_s_artifact_stdio_zip::schema::snapshot::{ZipEntry, ZipEntryMetadata};
use semio_s_artifact_stdio_zip::ZipSnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;

#[derive(Default)]
struct State { pages: BTreeMap<[u8; 32], Vec<u8>>, rollbacks: usize }
struct Sink(Rc<RefCell<State>>);
impl StagedPages for Sink {
    fn put(&mut self, hash: [u8; 32], bytes: Vec<u8>) -> Result<(), &'static str> { self.0.borrow_mut().pages.insert(hash, bytes); Ok(()) }
    fn rollback(&mut self) { let mut state = self.0.borrow_mut(); state.rollbacks += 1; state.pages.clear(); }
}

fn fixture() -> (Vec<u8>, Vec<u8>) {
    let law = parse(include_str!("../🔣️.json"), JsonMemberPolicy::Reject).unwrap();
    let padding = law["paddingBytes"].as_u64().unwrap() as usize;
    let mut json = format!("{{\"asset\":{{\"version\":\"2.0\"}},\"extras\":{{\"padding\":\"{}\"}}}}", "x".repeat(padding)).into_bytes();
    while json.len() % 4 != 0 { json.push(b' '); }
    let mut mesh = Vec::new();
    mesh.extend_from_slice(b"glTF"); mesh.extend_from_slice(&2u32.to_le_bytes());
    mesh.extend_from_slice(&((20 + json.len()) as u32).to_le_bytes());
    mesh.extend_from_slice(&(json.len() as u32).to_le_bytes()); mesh.extend_from_slice(b"JSON"); mesh.extend_from_slice(&json);
    let manifest = br#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#.to_vec();
    let metadata = ZipEntryMetadata { compression_method: 0, ..Default::default() };
    let mut archive = ZipSnapshot::default();
    archive.entries.push(ZipEntry { name: "catalog.json".into(), data: manifest, metadata: metadata.clone() });
    archive.entries.push(ZipEntry { name: "meshes/1.glb".into(), data: mesh.clone(), metadata });
    (encode_zip(&archive).unwrap(), mesh)
}

#[test]
fn stages_exact_large_mesh_and_rolls_back_cancelled_pages() {
    let (source, mesh) = fixture();
    assert!(mesh.len() > 750_000);
    let state = Rc::new(RefCell::new(State::default()));
    let mut job = StagedCatalog::new(&source, Sink(state.clone())).unwrap();
    while !job.advance(&source).unwrap() {}
    assert_eq!(job.progress(), (mesh.len(), mesh.len()));
    job.take(&source).unwrap().publish(|fragment, _| {
        let url = fragment["objectKinds"][0]["representations"][1]["url"].as_str().unwrap();
        let parsed = StoredReference::parse(url.strip_prefix("semio-blob:").unwrap()).unwrap();
        let [StoredReference::Bytes(reference)] = parsed.as_slice() else { panic!("expected byte reference") };
        let mut reader = semio_framework_replication_mutation::ByteTreeReader::new(reference).unwrap();
        let pages = state.borrow();
        while let Some(link) = reader.next() { reader.accept(&pages.pages[&link.hash]).unwrap(); }
        assert_eq!(reader.into_bytes().unwrap(), mesh);
        Ok(())
    }).unwrap();
    assert_eq!(state.borrow().rollbacks, 0);
    let state = Rc::new(RefCell::new(State::default()));
    { let mut job = StagedCatalog::new(&source, Sink(state.clone())).unwrap(); for _ in 0..5 { job.advance(&source).unwrap(); } job.cancel(); }
    assert_eq!(state.borrow().rollbacks, 1);
    assert!(state.borrow().pages.is_empty());
}
