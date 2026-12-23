use semio_s_artifact_procedural_3d_geometry_compute::testing::step_with_fuel;
use std::sync::Arc;
use semio_framework_3d_brep_engine::ShapeValue;
use super::*;
use semio_s_artifact_procedural_3d_geometry_value::GeometryValue;
use semio_s_artifact_procedural_3d_geometry_value::WidgetEvaluation;
use std::collections::BTreeMap;

use semio_s_artifact_procedural_3d_io_text::snapshot::catalogue::catalogue;
use semio_s_artifact_procedural_3d_geometry_phased_job_support as support;
use semio_s_artifact_procedural_3d_geometry_compute::KernelSession;
use semio_s_artifact_procedural_3d_geometry_compute::WidgetStep;

const FIXTURE: &str = include_str!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/🛠️brep-feature/🔣️.json");
const FIXTURE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/🛠️brep-feature/🔣️.json");

fn cube() -> Arc<ShapeValue> {
    let mut session = KernelSession::new();
    let handle = session.brep().box_prim_sync(2.0, 2.0, 2.0).expect("box");
    Arc::new(session.export(&handle).expect("export"))
}

fn run(id: &str, values: Vec<(&str, GeometryValue)>, fuel: usize) -> (usize, WidgetEvaluation) {
    let kind = support::kind_of(catalogue(), id);
    let values: BTreeMap<String, GeometryValue> = values.into_iter().map(|(port, value)| (port.to_string(), value)).collect();
    let entry = COMPUTES.iter().find(|entry| entry.id == id).expect("registered");
    support::slices((entry.start)(kind, WidgetInputs::new_cold("w", kind, values)), fuel)
}

#[test]
fn fixtures_are_refreshed_only_on_request() {
    if support::writing() {
        support::refresh(catalogue(), FIXTURE_PATH, FIXTURE, COMPUTES);
    }
}

#[test]
fn the_compute_table_and_the_fixture_cover_exactly_the_catalogue_kinds() {
    support::assert_category(catalogue(), "brep.feature", COMPUTES, FIXTURE);
}

#[test]
fn every_fixture_case_matches_the_analytic_numbers_the_third_party_reading_and_the_pinned_mesh_at_every_fuel() {
    assert!(support::run_fixture(catalogue(), FIXTURE, COMPUTES) >= 20);
}

#[test]
fn every_feature_is_a_stepped_job_that_yields_before_it_finishes() {
    let edges = {
        let mut session = KernelSession::new();
        let shape = cube();
        let imported = session.import(&shape).expect("import");
        let handle = imported.handle;
        let table = session.brep().deconstruct_sync(&handle).expect("deconstruct");
        let label = session.brep().label_of(&table.edges[0]).expect("label");
        SelectionValue { component: SelectionKind::Edge, ids: vec![label.0] }
    };
    let shape = GeometryValue::Shape(cube());
    for (id, values) in [
        ("brep.feature.fillet", vec![("shape", shape.clone()), ("radius", GeometryValue::Number(0.25))]),
        ("brep.feature.chamfer", vec![("shape", shape.clone()), ("distance", GeometryValue::Number(0.25))]),
        ("brep.feature.shell", vec![("shape", shape.clone()), ("thickness", GeometryValue::Number(0.2))]),
        ("brep.feature.offsetSolid", vec![("shape", shape.clone()), ("distance", GeometryValue::Number(0.25))]),
        ("brep.feature.filletEdges", vec![("shape", shape.clone()), ("edges", GeometryValue::Selection(edges.clone())), ("radius", GeometryValue::Number(0.25))]),
    ] {
        let (slices, evaluation) = run(id, values, 1);
        assert!(slices >= 2, "{id}: needed {slices} Working slices at fuel 1");
        assert!(evaluation.fault.is_none(), "{id}: {:?}", evaluation.fault);
    }
}

#[test]
fn a_selection_taken_from_an_older_value_goes_stale_once_the_labels_are_gone() {
    let (_, rounded) = run("brep.feature.fillet", vec![("shape", GeometryValue::Shape(cube())), ("radius", GeometryValue::Number(0.25))], usize::MAX);
    let GeometryValue::Shape(rounded) = rounded.outputs.get("shape").unwrap().clone() else { panic!("shape") };
    let plain = cube();
    let only_in_rounded = rounded.components(semio_framework_3d_brep_engine::GeometryKind::Edge).into_iter().map(|component| component.label.0).find(|label| !plain.components(semio_framework_3d_brep_engine::GeometryKind::Edge).iter().any(|edge| edge.label.0 == *label)).expect("the fillet mints new edge labels");
    let selection = SelectionValue { component: SelectionKind::Edge, ids: vec![only_in_rounded] };
    let (_, evaluation) = run("brep.feature.chamferEdges", vec![("shape", GeometryValue::Shape(plain)), ("edges", GeometryValue::Selection(selection)), ("distance", GeometryValue::Number(0.1))], usize::MAX);
    let fault = evaluation.fault.expect("stale");
    assert_eq!((fault.code.as_str(), fault.port.as_deref()), ("generation3d.geometry.selection-stale", Some("edges")));
    assert!(fault.message.en != fault.message.de);
}

#[test]
fn a_feature_never_edits_the_input_value() {
    let input = cube();
    let before = input.content_hash();
    let (_, evaluation) = run("brep.feature.fillet", vec![("shape", GeometryValue::Shape(input.clone())), ("radius", GeometryValue::Number(0.25))], usize::MAX);
    assert!(evaluation.fault.is_none());
    assert_eq!(input.content_hash(), before);
}

#[test]
fn cancelling_a_feature_midway_ends_in_the_cancelled_fault_without_outputs() {
    let kind = support::kind_of(catalogue(), "brep.feature.fillet");
    let values = BTreeMap::from([("shape".to_string(), GeometryValue::Shape(cube())), ("radius".to_string(), GeometryValue::Number(0.25))]);
    let mut job = (COMPUTES[0].start)(kind, WidgetInputs::new_cold("w", kind, values));
    assert!(matches!(step_with_fuel(&mut *job, 1), WidgetStep::Working { .. }));
    job.cancel();
    let WidgetStep::Done(evaluation) = step_with_fuel(&mut *job, 1) else { panic!("finished") };
    assert_eq!(evaluation.fault.expect("fault").code, "generation3d.geometry.cancelled");
    assert!(evaluation.outputs.is_empty());
}

#[test]
fn a_missing_or_mistyped_input_is_a_localized_fault_at_that_port_and_never_a_panic() {
    let (_, missing) = run("brep.feature.fillet", vec![("radius", GeometryValue::Number(0.25))], 1);
    let fault = missing.fault.expect("fault");
    assert_eq!((fault.code.as_str(), fault.port.as_deref()), ("generation3d.geometry.input-missing", Some("shape")));
    assert!(fault.message.en != fault.message.de);
    let (_, mistyped) = run("brep.feature.fillet", vec![("shape", GeometryValue::Number(1.0)), ("radius", GeometryValue::Number(0.25))], 1);
    assert_eq!(mistyped.fault.expect("fault").code, "generation3d.geometry.input-type");
}

#[path = "🧹️defeature.rs"]
mod defeature;

#[test]
fn every_adjusting_feature_reports_its_adjustment() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/🛠️brep-feature/📣️notices.json")).expect("fixture");
    let edge = {
        let mut session = KernelSession::new();
        let handle = session.import(&cube()).expect("import").handle;
        let table = session.brep().deconstruct_sync(&handle).expect("deconstruct");
        SelectionValue { component: SelectionKind::Edge, ids: vec![session.brep().label_of(&table.edges[0]).expect("label").0] }
    };
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["kind"].as_str().expect("kind");
        let mut values = vec![("shape", GeometryValue::Shape(cube()))];
        values.extend(case["numbers"].as_object().expect("numbers").iter().map(|(port, value)| (port.as_str(), GeometryValue::Number(value.as_f64().expect("number")))));
        if case["edge"].as_bool().expect("edge") {
            values.push(("edges", GeometryValue::Selection(edge.clone())));
        }
        let (_, evaluation) = run(id, values, usize::MAX);
        let codes: Vec<&str> = evaluation.notices.0.iter().map(|notice| notice.code.as_str()).collect();
        assert_eq!(codes, [case["code"].as_str().expect("code")], "{id}: {:?}", evaluation.fault);
    }
}
