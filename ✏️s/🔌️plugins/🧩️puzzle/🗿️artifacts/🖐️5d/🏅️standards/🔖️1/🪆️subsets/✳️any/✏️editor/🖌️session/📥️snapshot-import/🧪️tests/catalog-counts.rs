//! 🧪️ Catalog reserve counts preserve absent parent semantics without projecting rows.
use super::puzzle5d_kind_catalog_counts;
use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::Puzzle5dKindCatalogsExtra;
#[test]
fn typed_counts_match_language_neutral_vectors() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("catalog-counts.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let extra = row["extra"].as_array().map(|counts| { let mut value = Puzzle5dKindCatalogsExtra::default();
   value.parts.resize_with(counts[0].as_u64().unwrap() as usize, Default::default);
   value.grips.resize_with(counts[1].as_u64().unwrap() as usize, Default::default);
   value.fasteners.resize_with(counts[2].as_u64().unwrap() as usize, Default::default);
   value.ropes.resize_with(counts[3].as_u64().unwrap() as usize, Default::default); value });
  let expected: Vec<usize> = serde_json::from_value(row["expected"].clone()).unwrap();
  assert_eq!(puzzle5d_kind_catalog_counts(row["hasCatalog"].as_bool().unwrap(), extra.as_ref(), row["compatibility"].as_u64().unwrap() as usize).as_slice(), expected.as_slice());
 }
}

#[test]
fn rope_admission_matches_language_neutral_vectors() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("rope-admission.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dCatalogFastenerKind, Puzzle5dCatalogRopeKind};
  let ropes: Vec<_> = row["ropes"].as_array().unwrap().iter().map(|value| Puzzle5dCatalogRopeKind { id: value["id"].as_str().unwrap().into(), name: value["name"].as_str().unwrap_or_default().into(), default_fastener_kind: value["defaultFastenerKind"].as_str().unwrap().into(), ..Default::default() }).collect();
  let fasteners: Vec<_> = row["fasteners"].as_array().unwrap().iter().map(|value| Puzzle5dCatalogFastenerKind { id: value["id"].as_str().unwrap().into(), ..Default::default() }).collect();
  let result = super::block5d_rope_reference(row["reference"].as_str().unwrap(), &ropes).and_then(|index| {
   let Some(rope) = index.map(|i| &ropes[i]) else { return Ok(()); };
   let reference = &rope.default_fastener_kind;
   if reference.is_empty() { return Ok(()); }
   let mut count = 0;
   for fastener in &fasteners {
    let mut offset = 0;
    loop {
     match super::block5d_fastener_chunk(reference, &fastener.id, offset) {
      None => offset += 1024,
      Some(matched) => { count += usize::from(matched); break; }
     }
    }
   }
   if count == 1 { Ok(()) } else { Err("unresolved or ambiguous") }
  });
  assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{row}");
 }
}
