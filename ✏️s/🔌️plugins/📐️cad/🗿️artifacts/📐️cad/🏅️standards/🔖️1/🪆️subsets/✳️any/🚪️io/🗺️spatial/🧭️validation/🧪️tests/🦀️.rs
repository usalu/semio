//! 🧪️ Source-bound storage and primitive membership follow the independent neutral corpus.
use super::*;
use super::super::{SpatialBrepWire, SpatialModelWire};
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{DslValue, FromValue, RetainedCloneGrant};
use semio_s_artifact_stdio_semio_model::schema::snapshot::{Property, PropertySet, SemioModelSnapshot};

fn clock() -> Option<u64> { Some(1) }

fn read(input: &str) -> DslValue {
    semio_framework_pack_json::from_json_str(input, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn materialize(row: &DslValue, prefix: &str) -> SpatialModelspaceWire {
    let source = read(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"));
    let first_model = &source.get("models").unwrap().as_array().unwrap()[0];
    let first_brep = &source.get("breps").unwrap().as_array().unwrap()[0];
    let models = row.get("models").unwrap().as_array().unwrap().iter().enumerate().map(|(ordinal, id)| {
        let mut model = SemioModelSnapshot::from_value(first_model.get("semioModel").unwrap().clone()).unwrap();
        let element = &mut model.elements[0];
        let text = |key: &str, value: &str| Property { key: key.into(), value: PsetValue::Text { value: value.into() } };
        if let Some(primitive) = row.get("primitive").and_then(DslValue::as_str) {
            element.geometry = GeometryRef::None;
            element.psets.push(PropertySet { name: CAD_PRIMITIVE_PSET.into(), properties: vec![text("slot", "face"), text("primitiveId", &format!("{prefix}{primitive}")), text("kind", "face")] });
        } else {
            element.geometry = GeometryRef::Brep { brep_id: format!("{prefix}{}", row.get("geometry").unwrap().as_str().unwrap()) };
        }
        SpatialModelWire { id: ["spatial.shape", "spatial.building"][ordinal].into(), child_id: format!("{prefix}{}", id.as_str().unwrap()), semio_model: model }
    }).collect();
    let breps = row.get("breps").unwrap().as_array().unwrap().iter().map(|id| {
        let mut snapshot = SemioBrepSnapshot::from_value(first_brep.get("snapshot").unwrap().clone()).unwrap();
        snapshot.vertices[0].id.insert_str(0, prefix);
        SpatialBrepWire { child_id: format!("{prefix}{}", id.as_str().unwrap()), snapshot }
    }).collect();
    SpatialModelspaceWire { schema: "spatial.modelspace".into(), revision: 1, models, breps }
}

#[test]
fn original_spatial_validation_checks_exact_short_granted_membership_and_retires_indexes() {
    let law = read(include_str!("../../🧪️tests/🧫️fixtures/🧭️.json"));
    let prefix = "x".repeat(law.get("sharedPrefixBytes").unwrap().as_u64().unwrap() as usize);
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let narrow = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 192, ..grant };
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    for row in law.get("cases").unwrap().as_array().unwrap() {
        let source = materialize(row, &prefix);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(946), Generation(1), grant, clock, 100_000_000, 10_000_000);
        caller.retain_dispatch().unwrap();
        let mut validation = caller.turn(grant, |cx| Ok(SpatialModelspaceValidation::new(&source, cx))).unwrap();
        let foreign = materialize(row, &prefix);
        assert!(caller.turn(grant, |cx| validation.advance(&foreign, cx)).is_err());
        assert!(!caller.turn(denied, |cx| validation.advance(&source, cx)).unwrap());
        let mut accepted = None;
        for _ in 0..10_000 {
            match caller.turn(narrow, |cx| validation.advance(&source, cx)) {
                Ok(true) => { accepted = Some(true); break; }
                Err(_) => { accepted = Some(false); break; }
                Ok(false) => {}
            }
        }
        assert_eq!(accepted, row.get("accepted").and_then(DslValue::as_bool), "{row:?}");
        if accepted == Some(true) {
            assert!(caller.turn(grant, |cx| Ok(validation.matches_completed(&source, cx))).unwrap());
        }
        caller.cancel().cancel_now();
        for at in 0..100 {
            if caller.retirement_turn(grant, |cx| validation.close_step(cx)).unwrap() { break; }
            assert!(at < 99);
        }
        caller.retire(grant);
    }
}
