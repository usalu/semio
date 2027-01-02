//! 🧪️ Puzzle3D typed snapshot byte-root projection.

use super::*;
use semio_s_artifact_puzzle_3d_model::{Puzzle3dCatalogObjectKind, Puzzle3dKindCatalogs, Puzzle3dObject, Puzzle3dRepresentation};

#[test]
fn typed_snapshot_roots_match_the_shared_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let catalog = fixture["snapshot"]["catalog"][0].as_str().unwrap();
    let object = fixture["snapshot"]["objects"][0].as_str().unwrap();
    let mut snapshot = semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot::default();
    snapshot.meta.kind_catalogs = Some(Puzzle3dKindCatalogs { objects: vec![Puzzle3dCatalogObjectKind { id: "kind".into(), name: String::new(), label: String::new(), description: String::new(), icon: String::new(), image: String::new(), unit: String::new(), is_abstract: false, base_kinds: vec![], vortices: vec![], attributes: vec![], authors: vec![], variant: None, representations: vec![Puzzle3dRepresentation { id: "mesh".into(), name: "mesh".into(), url: catalog.into(), mime: "model/gltf-binary".into(), tags: vec![], lod: None, description: String::new(), attributes: vec![] }] }], ..Default::default() });
    snapshot.objects.push(Puzzle3dObject { representation_id: None, id: "object".into(), label: None, object_kind: None, anchor: Default::default(), origin: [0.0; 3], orientation: None, scale: None, mesh_url: Some(object.into()), vortices: vec![], hidden: false, locked: false });
    let snapshot = Puzzle3dPlaySnapshot::from_typed(snapshot);
    let empty = semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 };
    let mut output = [empty; 4];
    assert_eq!(Puzzle3dPlayApp::snapshot_byte_references(&snapshot, &mut output, &mut |_| true), Some(2));
    assert_eq!([output[0].byte_size, output[1].byte_size], [750001, 4]);
}
