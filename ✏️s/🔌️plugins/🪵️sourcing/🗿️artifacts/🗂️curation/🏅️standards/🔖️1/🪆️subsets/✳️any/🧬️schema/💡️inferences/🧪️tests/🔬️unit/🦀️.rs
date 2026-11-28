use crate::CurationSnapshot;
#[allow(unused_imports)]
use framework_schema::ArtifactSchema;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::inferences::entries::compute_curation_entries;

use crate::standards::v1::subsets::any::schema::inferences::*;
use crate::CuratedItem;
use protocol::Inference;

fn picked_snapshot() -> CurationSnapshot {
    CurationSnapshot { curated: vec![CuratedItem { object_id: "beam-glulam-gl24h".into(), count: 4 }, CuratedItem { object_id: "window-fixed-150x150".into(), count: 6 }], ..CurationSnapshot::default() }
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    let snapshot = picked_snapshot();
    assert_eq!(CurationInference::infer(&snapshot).expect("valid materialized inference fixture"), CurationInference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    assert_eq!(CurationInference::infer(&CurationSnapshot::default()).expect("valid materialized inference fixture"), CurationInference::default());
}

#[semio_framework_async_macros::async_test]
async fn entries_counts_curated_lines_and_total_quantity() {
    let inferred = CurationInference::infer(&picked_snapshot()).expect("valid materialized inference fixture");
    assert_eq!(inferred.entries.entry_count, 2);
    assert_eq!(inferred.entries.total_count, 10);
}

//#region 🧪️PuzzleCatalogFragment
fn sample_document() -> CurationSnapshot {
    crate::curation_snapshot_from_stock(&crate::schema::demo_stock(), Vec::new())
}

fn catalog_oracle() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔌️catalog-out/🔣️.json")).expect("catalog-out oracle fixture")
}

fn curated_document(oracle: &serde_json::Value) -> CurationSnapshot {
    let curated = oracle["curated"].as_array().expect("curated rows").iter().map(|row| CuratedItem { object_id: row["objectId"].as_str().expect("objectId").into(), count: row["count"].as_u64().expect("count") as u32 }).collect();
    crate::curation_snapshot_from_stock(&crate::schema::demo_stock(), curated)
}

fn fragment_json(document: &CurationSnapshot) -> serde_json::Value {
    serde_json::from_str(&semio_framework_pack_json::to_json_string(&sourcing_catalog_fragment(document))).expect("fragment json")
}

#[semio_framework_async_macros::async_test]
async fn sourcing_catalog_fragment_carries_the_curated_kinds_and_counts_in_the_puzzle3d_kit_catalog_shape() {
    let oracle = catalog_oracle();
    let fragment = sourcing_catalog_fragment(&curated_document(&oracle));
    let expected = &oracle["expected"];
    assert_eq!(fragment.get("schema").and_then(|value| value.as_str()), Some("manifest"));
    let object_kinds = fragment.get("objectKinds").and_then(|value| value.as_array()).expect("objectKinds array");
    let ids: Vec<&str> = object_kinds.iter().map(|row| row.get("id").and_then(|value| value.as_str()).expect("kind id")).collect();
    let expected_ids: Vec<&str> = expected["objectKindIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    assert_eq!(ids, expected_ids, "objectKinds are exactly the curated kinds in curation order");
    assert!(object_kinds.iter().all(|row| row.get("vortices").and_then(|value| value.as_array()).unwrap().is_empty()));
    assert_eq!(object_kinds[0].get("meshUrl"), Some(&semio_framework_value::DslValue::Null));
    let left = object_kinds.iter().find(|row| row.get("id").and_then(|value| value.as_str()) == Some("hexagonal-cut-concrete-forest-left")).expect("the curated concrete forest left");
    assert_eq!(left.get("meshUrl").and_then(|value| value.as_str()), Some(crate::schema::reuse::MESH_HEXAGONAL_CUT_CONCRETE_FOREST_LEFT));
    for key in ["vortexKinds", "cableKinds", "attractionKinds", "kindCompatibility"] {
        assert!(fragment.get(key).and_then(|value| value.as_array()).unwrap().is_empty(), "{key} stays empty");
    }
    let json = fragment_json(&curated_document(&oracle));
    assert_eq!(json["curated"], expected["curated"], "the counts ride in curation order");
    let total: u64 = json["curated"].as_array().unwrap().iter().map(|row| row["count"].as_u64().unwrap()).sum();
    assert_eq!(total, expected["totalCount"].as_u64().unwrap());
}

#[semio_framework_async_macros::async_test]
async fn sourcing_catalog_fragment_is_empty_without_curation_and_drops_unknown_curated_ids() {
    let oracle = catalog_oracle();
    let empty = fragment_json(&sample_document());
    assert!(empty["objectKinds"].as_array().unwrap().is_empty() && empty["curated"].as_array().unwrap().is_empty(), "an uncurated stock exports no kinds");
    let mut document = curated_document(&oracle);
    document.curated.push(CuratedItem { object_id: oracle["danglingObjectId"].as_str().unwrap().into(), count: 9 });
    assert_eq!(fragment_json(&document)["curated"], oracle["expected"]["curated"], "a curated id the stock does not hold is dropped");
}
//#endregion 🧪️PuzzleCatalogFragment
