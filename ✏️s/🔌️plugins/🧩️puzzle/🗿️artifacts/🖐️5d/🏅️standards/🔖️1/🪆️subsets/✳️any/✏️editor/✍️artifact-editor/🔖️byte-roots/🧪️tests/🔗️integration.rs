//! 🔗️ Typed Puzzle 5D byte-root ownership.

use super::*;
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dCatalogPartKind, Puzzle5dKindCatalogs, Puzzle5dRepresentation};
use crate::standards::v1::subsets::any::schema::kind_catalogs::{Puzzle5dCatalogPartKindExtra, Puzzle5dKindCatalogsExtra};

fn catalog(url: &str) -> Puzzle5dKindCatalogs {
    Puzzle5dKindCatalogs { parts: vec![Puzzle5dCatalogPartKind { representations: vec![Puzzle5dRepresentation { url: url.into(), ..Default::default() }], ..Default::default() }], ..Default::default() }
}

#[test]
fn typed_snapshot_and_catalog_history_enumerate_roots() {
    let before = format!("semio-blob:{}:750001b", "a".repeat(64));
    let after = format!("semio-blob:{}:4b", "b".repeat(64));
    let mut snapshot = crate::Puzzle5dSnapshot::default();
    snapshot.kind_catalogs_extra = Some(Puzzle5dKindCatalogsExtra { parts: vec![Puzzle5dCatalogPartKindExtra { representations: vec![Puzzle5dRepresentation { url: before.clone(), ..Default::default() }], ..Default::default() }], ..Default::default() });
    let mut part = crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart::default();
    part.part_3d.mesh_url = Some(after.clone());
    snapshot.parts.push(part);
    let snapshot = Puzzle5dPlaySnapshot::from_typed(snapshot);
    let empty = semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 };
    let mut output = [empty; 8];
    assert_eq!(Puzzle5dPlayApp::snapshot_byte_references(&snapshot, &mut output, &mut |_| true), Some(2));
    assert_eq!([output[0].byte_size, output[1].byte_size], [750001, 4]);
    for (url, size) in [(before.as_str(), 750001), (after.as_str(), 4)] {
        let mutation = crate::standards::v1::subsets::any::schema::mutations::replace_kind_catalogs::<Puzzle5dMutation>(Some(catalog(url)));
        assert_eq!(Puzzle5dPlayApp::mutation_byte_references(&mutation, &mut output, &mut |_| true), Some(1));
        assert_eq!(output[0].byte_size, size);
    }
}
