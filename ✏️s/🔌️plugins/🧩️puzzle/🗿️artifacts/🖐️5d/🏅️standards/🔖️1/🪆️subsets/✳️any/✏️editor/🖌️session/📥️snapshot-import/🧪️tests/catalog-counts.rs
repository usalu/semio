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
