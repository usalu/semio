use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::StoreyAnnotations;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::curtain_layout::CurtainLayout;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::diagnostics::{Diagnostic, DiagnosticIndex};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{SolidEntry, SolidKey};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::components::ComponentEntry;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::inferences::families::FamilyValue;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::mep::clash::MepClashes;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::mep::MepValue;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::inferences::clash_sets::{ClashSetResult, SolidProbe};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::rule_results::RuleResult;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::opening_frames::{CutRect, HostExtent, OpeningFrame};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::inferences::phase_visibility::PhaseVisibility;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanLinework;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::{ElementQuantity, QuantityTotals};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::ScheduleTable;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::zones::{SchemeTotals, ZoneTotals};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::spaces::StoreyRooms;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::stair_runs::StairRun;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::inferences::ramp_runs::RampRun;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::StoreyLevel;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::joins::Band;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::SheetLayout;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::AttachSurface;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::effective_properties::EffectiveProperties;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::energy_envelope::{EnergyScope, EnergyTotals, EnvelopeSpace};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::WallLayout;
#[allow(unused_imports)]
use semio_framework_value::DslValue;
#[allow(unused_imports)]
use std::collections::BTreeMap;
#[allow(unused_imports)]
use std::sync::Arc;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::{take_computed, take_hashed};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
use protocol::Inference;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Opening, Wall};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::walls_and_curtain_walls::WallPatch;
use semio_framework_test_fixtures::fixture_text;
use std::time::Instant;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

static FULL: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/📸️snapshot/🔣️.json"));

fn line(from: (f64, f64), to: (f64, f64)) -> Axis {
    Axis::Line { start: Point2 { x: from.0, y: from.1 }, end: Point2 { x: to.0, y: to.1 } }
}

fn big_model(rows: usize, columns: usize, windows: usize) -> ModelSnapshot {
    let mut snapshot: ModelSnapshot = from_json_str((*FULL), JsonMemberPolicy::Reject).expect("the snapshot decodes");
    let template: Wall = snapshot.walls["w-south"].clone();
    let window = snapshot.openings["o-win-1"].clone();
    snapshot.walls.cold_clear();
    snapshot.openings.cold_clear();
    snapshot.curtain_walls.cold_clear();
    snapshot.spaces.cold_clear();
    snapshot.columns.cold_clear();
    snapshot.beams.cold_clear();
    snapshot.slabs.cold_clear();
    snapshot.stairs.cold_clear();
    snapshot.railings.cold_clear();
    snapshot.roofs.cold_clear();
    let side = 4.0;
    for row in 0..=rows {
        for column in 0..columns {
            let (x, y) = (column as f64 * side, row as f64 * side);
            snapshot.walls.cold_insert(format!("h-{row:03}-{column:03}"), Wall { axis: line((x, y), (x + side, y)), ..template.clone() });
        }
    }
    for column in 0..=columns {
        for row in 0..rows {
            let (x, y) = (column as f64 * side, row as f64 * side);
            snapshot.walls.cold_insert(format!("v-{column:03}-{row:03}"), Wall { axis: line((x, y), (x, y + side)), ..template.clone() });
        }
    }
    let hosts: Vec<String> = snapshot.walls.keys().filter(|id| id.starts_with("h-")).step_by(3).take(windows).cloned().collect();
    for (at, host) in hosts.into_iter().enumerate() {
        snapshot.openings.cold_insert(format!("o-{at:03}"), Opening { host, offset: 1.5, ..window.clone() });
    }
    snapshot
}

#[test]
fn a_change_nobody_recorded_is_walked_by_the_rows_it_differs_in() {
    let base = big_model(3, 3, 3);
    let mut session = ModelInferenceSession::new();
    session.sync(&base);
    let mut changed = base.clone();
    changed.walls.get_mut("h-001-001").expect("the wall").axis = line((4.0, 4.5), (8.0, 4.5));
    let mut fewer = base.clone();
    fewer.openings = Default::default();
    for (what, snapshot) in [("a moved wall", &changed), ("its undo", &base), ("removed windows", &fewer), ("their undo", &base)] {
        session.sync(snapshot);
        assert!(session.report().carried > 0, "{what} carries what it did not touch: {:?}", session.report());
        assert_eq!(session.inference(), &semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference::infer(snapshot).expect("infers"), "{what} equals a fresh inference");
    }
}

/// 🏁️ The release benchmark of the incremental update: one wall moved in a model of 511 walls and 64 windows. Run `cargo test --release -p semio-s-artifact-bim-model --lib -- --ignored --nocapture one_wall_move`.
#[test]
#[ignore = "release benchmark"]
fn one_wall_move_in_511_walls_and_64_windows_updates_in_under_15_ms() {
    let mut snapshot = big_model(15, 16, 64);
    assert_eq!((snapshot.walls.len(), snapshot.openings.len()), (511, 64));
    let mut session = ModelInferenceSession::new();
    let start = Instant::now();
    session.update(&snapshot, &ModelDiff::default());
    let first = start.elapsed();
    let nodes = session.report().nodes;
    let mut samples = Vec::new();
    let mut last = session.report().clone();
    for row in 1..=9usize {
        let y = row as f64 * 4.0 + 0.5;
        let moved = ModelDiff::walls(format!("h-{row:03}-007"), Entry::Patched(WallPatch { axis: Some(line((28.0, y), (32.0, y))), ..Default::default() }));
        snapshot = protocol::apply_diff_cold(&moved, &snapshot).expect("applies");
        let start = Instant::now();
        session.update(&snapshot, &moved);
        samples.push(start.elapsed());
        last = session.report().clone();
    }
    samples.sort();
    let median = samples[samples.len() / 2];
    let start = Instant::now();
    let fresh = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference::infer(&snapshot).expect("infers");
    let fresh_time = start.elapsed();
    assert_eq!(session.inference(), &fresh, "the incremental result equals a fresh inference");
    println!("bench one wall move: nodes {nodes}, first update {first:?}, move min {:?} median {median:?} max {:?}, fresh infer {fresh_time:?}, last report {last:?}", samples[0], samples[samples.len() - 1]);
    take_computed();
    take_hashed();
    if !cfg!(debug_assertions) {
        assert!(median.as_millis() < 15, "one wall move took {median:?}");
    }
}

fn noted() -> semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff {
    let issue = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Issue { title: "Check".into(), description: String::new(), status: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::IssueStatus::Open, priority: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::IssuePriority::Normal, assignee: String::new(), author: "UG".into(), created: "2026-10-09".into(), labels: Vec::new(), elements: Vec::new(), clash: None, viewpoint: None };
    semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff::issues("i-law", semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry::Created(issue))
}

mod annotations {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_hashed;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use protocol::Inference;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::documentation::{AnnotationStylePatch, DimensionPatch, TextNotePatch};
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::columns_beams_slabs::ColumnPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::ceilings_roofs_openings::OpeningPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::site_and_spaces::StoreyPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::library::WallTypePatch;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
    use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    static ROOM: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🪧️annotation-layout/🏠️room/📸️snapshot/🔣️.json"));

    fn room() -> ModelSnapshot {
        from_json_str((*ROOM), JsonMemberPolicy::Reject).expect("the room decodes")
    }

    fn settle(session: &mut ModelInferenceSession, snapshot: &ModelSnapshot) {
        session.update(snapshot, &ModelDiff::default());
    }

    #[test]
    fn annotations_are_cache_transparent_warm_equals_cold_equals_uncached() {
        let snapshot = room();
        let uncached = ModelInference::infer(&snapshot).expect("infers");
        assert!(!uncached.annotations["st-ground"].dimensions.is_empty() && !uncached.annotations["st-ground"].tags.is_empty());
        take_hashed();
        let mut session = ModelInferenceSession::new();
        let cold = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed_by_kind.get("annotation"), Some(&1), "one node per annotated storey: {:?}", session.report());
        assert_eq!(cold.annotations, uncached.annotations);
        let warm = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed, 0, "a second refresh is all cache hits");
        assert_eq!(warm.annotations, uncached.annotations);
        assert_eq!(warm, uncached);
        assert_eq!(cold, uncached);
        assert!(!uncached.annotations.contains_key("st-first"), "a storey without annotations has no node");
    }

    #[test]
    fn a_diff_the_graph_does_not_read_is_gated_and_computes_no_annotation() {
        let snapshot = room();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let before = session.inference().clone();
        let noted = super::noted();
        let after = protocol::apply_diff_cold(&noted, &snapshot).expect("applies");
        let served = session.update(&after, &noted).clone();
        assert!(session.report().gated && session.report().computed == 0 && session.report().computed_by_kind.get("annotation").is_none(), "{:?}", session.report());
        assert_eq!(served, before);
        assert_eq!(served, ModelInference::infer(&after).expect("infers"));
    }

    #[test]
    fn an_annotation_diff_is_not_gated_and_recomputes_only_the_annotation_nodes_that_read_it() {
        let snapshot = room();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let edit = ModelDiff::text_notes("note-1", Entry::Patched(TextNotePatch { text: Some("Verified".into()), ..Default::default() }));
        let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
        let incremental = session.update(&after, &edit).clone();
        let report = session.report().clone();
        assert!(!report.gated && report.computed_by_kind.get("annotation") == Some(&1), "{report:?}");
        assert_eq!(report.computed_by_kind.get("wall-layout"), None, "a note edit touches no layout");
        assert_eq!(report.computed_by_kind.get("storey"), None);
        assert_eq!(incremental.annotations["st-ground"].notes["note-1"].text, "Verified");
        assert_eq!(incremental, ModelInference::infer(&after).expect("infers"));
    }

    #[test]
    fn every_authored_input_of_an_annotation_recomputes_it_and_equals_a_fresh_inference() {
        let mut current = room();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &current);
        let edits: Vec<(&str, ModelDiff, bool)> = vec![
            ("dimension offset", ModelDiff::dimensions("dim-south", Entry::Patched(DimensionPatch { offset: Some(-1.5), ..Default::default() })), true),
            ("style precision", ModelDiff::annotation_styles("as-plan", Entry::Patched(AnnotationStylePatch { precision: Some(1), ..Default::default() })), true),
            ("anchored column", ModelDiff::columns("col-1", Entry::Patched(ColumnPatch { position: Some(Point2 { x: 5.0, y: 2.0 }), ..Default::default() })), true),
            ("anchored opening", ModelDiff::openings("o-win", Entry::Patched(OpeningPatch { offset: Some(3.0), ..Default::default() })), true),
            ("type name read by a tag", ModelDiff::wall_types("wt-300", Entry::Patched(WallTypePatch { name: Some("Brick 300 renamed".into()), ..Default::default() })), true),
            ("storey above", ModelDiff::storeys("st-first", Entry::Patched(StoreyPatch { height: Some(3.3), ..Default::default() })), false),
        ];
        let stages: Vec<ModelSnapshot> = edits.iter().map(|(_, edit, _)| {
            current = protocol::apply_diff_cold(edit, &current).expect("the edit applies");
            current.clone()
        }).collect();
        let fresh: Vec<ModelInference> = std::thread::scope(|scope| {
            let runs: Vec<_> = stages.iter().map(|stage| scope.spawn(|| ModelInference::infer(stage).expect("infers"))).collect();
            runs.into_iter().map(|run| run.join().expect("the fresh reference infers")).collect()
        });
        for (((what, edit, reads), stage), fresh) in edits.iter().zip(&stages).zip(&fresh) {
            let incremental = session.update(stage, edit).clone();
            let report = session.report().clone();
            assert_eq!(report.computed_by_kind.get("annotation").copied().unwrap_or(0), usize::from(*reads), "{what}: {report:?}");
            assert_eq!(incremental, *fresh, "{what}: the incremental result equals a fresh inference");
        }
        let set = &session.inference().annotations["st-ground"];
        assert_eq!(set.tags["tag-type"].text, "Brick 300 renamed");
        assert_eq!(set.dimensions["dim-south"].segments[0].text, "8.0");
    }

    #[test]
    fn deleting_the_annotations_of_a_storey_removes_its_node_and_its_entry() {
        let mut snapshot = room();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        snapshot.dimensions.cold_clear();
        snapshot.tags.cold_clear();
        snapshot.text_notes.cold_clear();
        snapshot.leaders.cold_clear();
        let after = session.refresh(&snapshot).clone();
        assert!(after.annotations.is_empty(), "no annotation, no node, no entry");
        assert_eq!(after, ModelInference::infer(&snapshot).expect("infers"));
    }
}

mod ceilings {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_hashed;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use protocol::Inference;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Ceiling, CeilingType};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Layer, LayerFunction, Point2, Vertex};
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::ceilings_roofs_openings::CeilingPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::library::CeilingTypePatch;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
    use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    static HOUSE: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/📸️snapshot/🔣️.json"));

    fn corner(x: f64, y: f64) -> Vertex {
        Vertex { point: Point2 { x, y }, bulge: 0.0 }
    }

    fn layer(material: &str, thickness: f64) -> Layer {
        Layer { material: material.into(), thickness, function: LayerFunction::Finish }
    }

    fn hung_house() -> ModelSnapshot {
        let mut snapshot: ModelSnapshot = from_json_str((*HOUSE), JsonMemberPolicy::Reject).expect("the house decodes");
        let material = snapshot.materials.keys().next().cloned().expect("a material");
        snapshot.ceiling_types.cold_insert("ct-board".into(), CeilingType { name: "Board".into(), layers: vec![layer(&material, 0.0625)] });
        snapshot.ceilings.cold_insert("ce-hall".into(), Ceiling { storey: "st-ground".into(), ceiling_type: "ct-board".into(), boundary: vec![corner(-50.0, -50.0), corner(50.0, -50.0), corner(50.0, 50.0), corner(-50.0, 50.0)], holes: Vec::new(), offset: 0.6, slope: None, name: "Hall".into() });
        snapshot
    }

    fn settle(session: &mut ModelInferenceSession, snapshot: &ModelSnapshot) {
        session.update(snapshot, &ModelDiff::default());
    }

    #[test]
    fn ceilings_are_cache_transparent_warm_equals_cold_equals_uncached() {
        let snapshot = hung_house();
        let uncached = ModelInference::infer(&snapshot).expect("infers");
        assert!(uncached.element_solids.contains_key("ce-hall") && uncached.quantities.elements.contains_key("ce-hall") && !uncached.spaces["sp-1"].ceiling.is_empty());
        take_hashed();
        let mut session = ModelInferenceSession::new();
        let cold = session.refresh(&snapshot).clone();
        assert!(session.report().computed_by_kind.get("solid").copied().unwrap_or(0) > 0 && !session.report().gated, "{:?}", session.report());
        let warm = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed, 0, "a second refresh is all cache hits");
        assert_eq!((cold, warm), (uncached.clone(), uncached));
    }

    #[test]
    fn a_ceiling_drop_recomputes_its_solid_and_the_rooms_of_its_storey_and_nothing_else() {
        let snapshot = hung_house();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let before = session.inference().spaces["sp-1"].clear_height;
        let edit = ModelDiff::ceilings("ce-hall", Entry::Patched(CeilingPatch { offset: Some(0.9), ..Default::default() }));
        let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
        let incremental = session.update(&after, &edit).clone();
        let report = session.report().clone();
        assert!(!report.gated, "{report:?}");
        assert_eq!((report.computed_by_kind.get("solid"), report.computed_by_kind.get("room")), (Some(&1), Some(&1)), "the solid of the ceiling and the rooms of the ground storey: {report:?}");
        for untouched in ["storey", "wall-layout", "band", "opening-frame", "stair-run"] {
            assert_eq!(report.computed_by_kind.get(untouched), None, "{untouched}: {report:?}");
        }
        assert!((before - incremental.spaces["sp-1"].clear_height - 0.3).abs() < 1e-9, "the clear height drops by the 0.3 m the ceiling hangs lower");
        assert_eq!(incremental, ModelInference::infer(&after).expect("infers"), "the incremental result equals a fresh inference");
    }

    #[test]
    fn a_ceiling_type_edit_recomputes_the_solid_and_the_rooms_and_a_name_edit_neither() {
        let snapshot = hung_house();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let renamed = ModelDiff::ceilings("ce-hall", Entry::Patched(CeilingPatch { name: Some("Entrance Hall".into()), ..Default::default() }));
        let named = protocol::apply_diff_cold(&renamed, &snapshot).expect("applies");
        let served = session.update(&named, &renamed).clone();
        let report = session.report().clone();
        assert_eq!((report.computed_by_kind.get("solid"), report.computed_by_kind.get("room")), (None, None), "{report:?}");
        assert_eq!(served, ModelInference::infer(&named).expect("infers"));
        let material = named.materials.keys().next().cloned().expect("a material");
        let thicker = ModelDiff::ceiling_types("ct-board", Entry::Patched(CeilingTypePatch { layers: Some(vec![layer(&material, 0.0625), layer(&material, 0.05)]), ..Default::default() }));
        let deeper = protocol::apply_diff_cold(&thicker, &named).expect("applies");
        let incremental = session.update(&deeper, &thicker).clone();
        let report = session.report().clone();
        assert_eq!((report.computed_by_kind.get("solid"), report.computed_by_kind.get("room")), (Some(&1), Some(&1)), "{report:?}");
        assert_eq!(incremental, ModelInference::infer(&deeper).expect("infers"));
    }

    #[test]
    fn a_diff_the_graph_does_not_read_is_gated_and_deleting_the_last_ceiling_removes_its_nodes() {
        let mut snapshot = hung_house();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let noted = super::noted();
        let after = protocol::apply_diff_cold(&noted, &snapshot).expect("applies");
        session.update(&after, &noted);
        assert!(session.report().gated && session.report().computed == 0, "{:?}", session.report());
        snapshot.ceilings.cold_clear();
        let removed = session.refresh(&snapshot).clone();
        assert!(!removed.element_solids.contains_key("ce-hall") && !removed.quantities.elements.contains_key("ce-hall") && removed.spaces["sp-1"].ceiling.is_empty());
        assert_eq!(removed, ModelInference::infer(&snapshot).expect("infers"));
    }
}

mod wall_depth {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_hashed;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use protocol::Inference;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::{Assigned, Entry};
    use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::ceilings_roofs_openings::RoofPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::columns_beams_slabs::SlabPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::walls_and_curtain_walls::WallPatch;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{RoofShape, Slope};
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    static ATTIC: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🧗️wall-depth/🏠️attic/📸️snapshot/🔣️.json"));

    fn attic() -> ModelSnapshot {
        from_json_str((*ATTIC), JsonMemberPolicy::Reject).expect("the attic decodes")
    }

    fn settle(session: &mut ModelInferenceSession, snapshot: &ModelSnapshot) {
        session.update(snapshot, &ModelDiff::default());
    }

    #[test]
    fn attached_walls_are_cache_transparent_warm_equals_cold_equals_uncached() {
        let snapshot = attic();
        let uncached = ModelInference::infer(&snapshot).expect("infers");
        assert!(uncached.wall_layout["w-east"].top_profile.len() == 3 && !uncached.wall_layout["w-base"].base_profile.is_empty() && uncached.element_solids.contains_key("ws-door"));
        take_hashed();
        let mut session = ModelInferenceSession::new();
        let cold = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed_by_kind.get("surface"), Some(&3), "two roofs and a slab: {:?}", session.report());
        let warm = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed, 0, "a second refresh is all cache hits");
        assert_eq!((cold, warm), (uncached.clone(), uncached));
    }

    #[test]
    fn a_roof_edit_recomputes_its_surface_and_the_walls_attached_to_it_and_nothing_else() {
        let snapshot = attic();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let before = session.inference().wall_layout["w-hip"].top_z;
        let edit = ModelDiff::roofs("r-hip", Entry::Patched(RoofPatch { shape: Some(RoofShape::Hip { pitch: 0.5 }), ..Default::default() }));
        let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
        let incremental = session.update(&after, &edit).clone();
        let report = session.report().clone();
        assert!(!report.gated, "{report:?}");
        assert_eq!((report.computed_by_kind.get("surface"), report.computed_by_kind.get("wall-layout")), (Some(&1), Some(&1)), "the surface of the hip roof and the layout of the wall under it: {report:?}");
        for untouched in ["storey", "band", "opening-frame"] {
            assert_eq!(report.computed_by_kind.get(untouched), None, "{untouched}: {report:?}");
        }
        assert!(incremental.wall_layout["w-hip"].top_z > before, "a steeper hip roof lifts the ridge plateau");
        assert!(close_eq(incremental.wall_layout["w-east"].top_z, session_free_top("w-east", &snapshot)), "the gable room is untouched");
        assert_eq!(incremental, ModelInference::infer(&after).expect("infers"), "the incremental result equals a fresh inference");
    }

    fn close_eq(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-12
    }

    fn session_free_top(wall: &str, snapshot: &ModelSnapshot) -> f64 {
        ModelInference::infer(snapshot).expect("infers").wall_layout[wall].top_z
    }

    #[test]
    fn a_slab_edit_moves_the_base_of_the_wall_that_stands_on_it_and_its_sweep() {
        let snapshot = attic();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let base_before = session.inference().wall_layout["w-base"].base_z;
        let edit = ModelDiff::slabs("sl-slope", Entry::Patched(SlabPatch { slope: Some(Assigned::new(Some(Slope { direction: 0.0, angle: 0.2 }))), ..Default::default() }));
        let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
        let incremental = session.update(&after, &edit).clone();
        let report = session.report().clone();
        assert_eq!((report.computed_by_kind.get("surface"), report.computed_by_kind.get("wall-layout")), (Some(&1), Some(&1)), "{report:?}");
        assert_eq!(report.computed_by_kind.get("solid"), Some(&3), "the slab, the wall on it and its baseboard: {report:?}");
        assert!(incremental.wall_layout["w-base"].base_z < base_before, "the base fell with the slab");
        assert_eq!(incremental, ModelInference::infer(&after).expect("infers"));
    }

    #[test]
    fn an_edit_of_a_wall_that_attaches_to_nothing_computes_no_surface_and_a_foreign_diff_is_gated() {
        let snapshot = attic();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let edit = ModelDiff::walls("w-rail", Entry::Patched(WallPatch { base_offset: Some(0.1), ..Default::default() }));
        let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
        let incremental = session.update(&after, &edit).clone();
        assert_eq!(session.report().computed_by_kind.get("surface"), None, "{:?}", session.report());
        assert_eq!(incremental, ModelInference::infer(&after).expect("infers"));
        let noted = super::noted();
        let named = protocol::apply_diff_cold(&noted, &after).expect("applies");
        session.update(&named, &noted);
        assert!(session.report().gated && session.report().computed == 0, "{:?}", session.report());
    }

    #[test]
    fn deleting_the_last_attached_wall_removes_the_surface_nodes() {
        let mut snapshot = attic();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        for id in ["w-east", "w-north", "w-west", "w-south", "w-hip", "w-base"] {
            snapshot.walls.cold_remove(id);
        }
        snapshot.wall_sweeps.cold_remove("ws-slope");
        let after = session.refresh(&snapshot).clone();
        assert_eq!(after, ModelInference::infer(&snapshot).expect("infers"));
        assert_eq!(session.report().computed_by_kind.get("surface"), None, "no wall attaches any more, so no surface node is planned");
    }
}

mod sheets {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_hashed;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use protocol::Inference;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
    use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::site_and_spaces::StoreyPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::documentation::{SheetPatch, ViewportPatch};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Sheet, Viewport};
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    static FULL: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/📸️snapshot/🔣️.json"));

    fn placed() -> ModelSnapshot {
        let mut snapshot: ModelSnapshot = from_json_str((*FULL), JsonMemberPolicy::Reject).expect("the house decodes");
        snapshot.sheets.cold_insert("sh-plans".into(), Sheet::standard("A-101", "Plans"));
        snapshot.sheets.cold_insert("sh-elevations".into(), Sheet::standard("A-301", "Elevations"));
        snapshot.viewports.cold_insert("vp-ground".into(), Viewport::standard("sh-plans", "v-plan-st-ground", Point2 { x: 30.0, y: 30.0 }));
        snapshot.viewports.cold_insert("vp-south".into(), Viewport::standard("sh-elevations", "v-elevation-south", Point2 { x: 30.0, y: 30.0 }));
        snapshot
    }

    fn settle(session: &mut ModelInferenceSession, snapshot: &ModelSnapshot) {
        session.update(snapshot, &ModelDiff::default());
    }

    fn apply(session: &mut ModelInferenceSession, snapshot: &mut ModelSnapshot, edit: &ModelDiff) -> ModelInference {
        *snapshot = protocol::apply_diff_cold(edit, snapshot).expect("the edit applies");
        session.update(snapshot, edit).clone()
    }

    #[test]
    fn sheets_are_cache_transparent_warm_equals_cold_equals_uncached() {
        let snapshot = placed();
        let uncached = ModelInference::infer(&snapshot).expect("infers");
        assert_eq!(uncached.sheet_layouts.len(), 2);
        assert_eq!(uncached.sheet_layouts["sh-plans"].viewports.len(), 1);
        take_hashed();
        let mut session = ModelInferenceSession::new();
        let cold = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed_by_kind.get("sheet"), Some(&2), "one node per sheet: {:?}", session.report());
        assert_eq!(cold, uncached);
        let warm = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed, 0, "a second refresh is all cache hits");
        assert_eq!(warm, uncached);
    }

    #[test]
    fn a_diff_the_graph_does_not_read_is_gated_and_computes_no_sheet() {
        let mut snapshot = placed();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let before = session.inference().clone();
        let noted = super::noted();
        let served = apply(&mut session, &mut snapshot, &noted);
        assert!(session.report().gated && session.report().computed == 0 && session.report().computed_by_kind.get("sheet").is_none(), "{:?}", session.report());
        assert_eq!(served, before);
        assert_eq!(served, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn a_sheet_diff_recomputes_only_its_sheet_and_no_view() {
        let mut snapshot = placed();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let edit = ModelDiff::sheets("sh-plans", Entry::Patched(SheetPatch { drawn_by: Some("UG".into()), ..Default::default() }));
        let incremental = apply(&mut session, &mut snapshot, &edit);
        let report = session.report().clone();
        assert!(!report.gated && report.computed_by_kind.get("sheet") == Some(&1), "{report:?}");
        assert_eq!(report.computed_by_kind.get("view"), None, "a title block edit redraws no view");
        assert_eq!(report.computed_by_kind.get("storey"), None);
        assert_eq!(incremental, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn a_viewport_diff_recomputes_the_sheet_that_holds_it_and_equals_a_fresh_inference() {
        let mut snapshot = placed();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let edits = [
            ModelDiff::viewports("vp-south", Entry::Patched(ViewportPatch { scale: Some(50), ..Default::default() })),
            ModelDiff::viewports("vp-south", Entry::Patched(ViewportPatch { position: Some(Point2 { x: 60.0, y: 40.0 }), ..Default::default() })),
            ModelDiff::viewports("vp-south", Entry::Patched(ViewportPatch { view: Some("v-elevation-east".into()), ..Default::default() })),
        ];
        let mut stage = snapshot.clone();
        let stages: Vec<ModelSnapshot> = edits.iter().map(|edit| {
            stage = protocol::apply_diff_cold(edit, &stage).expect("the edit applies");
            stage.clone()
        }).collect();
        let fresh: Vec<ModelInference> = std::thread::scope(|scope| {
            let runs: Vec<_> = stages.iter().map(|stage| scope.spawn(|| ModelInference::infer(stage).expect("infers"))).collect();
            runs.into_iter().map(|run| run.join().expect("the fresh reference infers")).collect()
        });
        for (edit, fresh) in edits.iter().zip(&fresh) {
            let incremental = apply(&mut session, &mut snapshot, edit);
            let report = session.report().clone();
            assert_eq!(report.computed_by_kind.get("sheet"), Some(&1), "{report:?}");
            assert_eq!(incremental, *fresh);
        }
        assert_eq!(session.inference().sheet_layouts["sh-elevations"].viewports[0].scale, 50);
    }

    #[test]
    fn a_model_edit_that_changes_a_drawn_view_recomputes_the_sheet_that_places_it() {
        let mut snapshot = placed();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let edit = ModelDiff::storeys("st-ground", Entry::Patched(StoreyPatch { height: Some(3.3), ..Default::default() }));
        let incremental = apply(&mut session, &mut snapshot, &edit);
        assert!(session.report().computed_by_kind.get("sheet").copied().unwrap_or(0) >= 1, "{:?}", session.report());
        assert_eq!(incremental, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn deleting_the_last_sheet_removes_its_node_and_its_entry() {
        let mut snapshot = placed();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        snapshot.viewports.cold_clear();
        snapshot.sheets.cold_clear();
        let after = session.refresh(&snapshot).clone();
        assert!(after.sheet_layouts.is_empty(), "no sheet, no node, no entry");
        assert_eq!(after, ModelInference::infer(&snapshot).expect("infers"));
    }
}

mod coordination {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{ModelInferenceSession, kinds, plan, ModelNode};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, IssuePriority, IssueStatus, Point2, RuleKind, RuleScope, RuleSeverity};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Issue, Rule};
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::columns_beams_slabs::BeamPatch;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::patches::coordination::ClashSetPatch;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
    use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
    use protocol::Inference;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    static FRAME: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🧨️clash-sets/🏢️frame/📸️snapshot/🔣️.json"));

    fn frame() -> ModelSnapshot {
        let mut snapshot: ModelSnapshot = from_json_str((*FRAME), JsonMemberPolicy::Reject).expect("the frame decodes");
        snapshot.rules.cold_insert("rl-door".into(), Rule { name: "Door".into(), kind: RuleKind::MinDoorWidth, limit: 0.9, severity: RuleSeverity::Warning, scope: RuleScope::all() });
        snapshot
    }

    fn settle(session: &mut ModelInferenceSession, snapshot: &ModelSnapshot) {
        session.update(snapshot, &ModelDiff::default());
    }

    fn apply(session: &mut ModelInferenceSession, snapshot: &mut ModelSnapshot, edit: &ModelDiff) -> ModelInference {
        *snapshot = protocol::apply_diff_cold(edit, snapshot).expect("the edit applies");
        session.update(snapshot, edit).clone()
    }

    fn clashes(inference: &ModelInference, set: &str) -> Vec<(String, String)> {
        inference.clash_sets[set].clashes.iter().map(|clash| (clash.first.clone(), clash.second.clone())).collect()
    }

    #[test]
    fn clash_sets_and_rules_are_cache_transparent_warm_equals_cold_equals_uncached() {
        let snapshot = frame();
        let uncached = ModelInference::infer(&snapshot).expect("infers");
        assert_eq!(uncached.clash_sets.len(), 3);
        assert_eq!(uncached.rule_results.len(), 1);
        assert!(uncached.clash_sets.values().any(|result| result.hard() > 0), "the frame has hard clashes");
        let mut session = ModelInferenceSession::new();
        let cold = session.refresh(&snapshot).clone();
        let report = session.report().clone();
        assert_eq!(report.computed_by_kind.get("clash-set"), Some(&3), "{report:?}");
        assert_eq!(report.computed_by_kind.get("rule"), Some(&1), "{report:?}");
        assert!(report.computed_by_kind.get("probe").copied().unwrap_or(0) >= 5, "{report:?}");
        assert_eq!(cold, uncached);
        let warm = session.refresh(&snapshot).clone();
        assert_eq!(session.report().computed, 0, "a second refresh is all cache hits");
        assert_eq!(warm, uncached);
    }

    #[test]
    fn a_diff_the_graph_does_not_read_computes_nothing_of_the_coordination() {
        let mut snapshot = frame();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let noted = super::noted();
        apply(&mut session, &mut snapshot, &noted);
        assert!(session.report().gated && session.report().computed == 0, "{:?}", session.report());
        let issue = Issue { title: "Check".into(), description: String::new(), status: IssueStatus::Open, priority: IssuePriority::Normal, assignee: String::new(), author: "UG".into(), created: "2026-10-09".into(), labels: Vec::new(), elements: vec!["w-1".into()], clash: None, viewpoint: None };
        let served = apply(&mut session, &mut snapshot, &ModelDiff::issues("i-1", Entry::Created(issue)));
        assert!(session.report().gated && session.report().computed == 0, "an issue is authored data no inference reads: {:?}", session.report());
        assert_eq!(served, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn a_clash_set_diff_recomputes_only_its_set_and_no_solid_or_probe() {
        let mut snapshot = frame();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let edit = ModelDiff::clash_sets("cs-frame", Entry::Patched(ClashSetPatch { tolerance: Some(0.01), ..Default::default() }));
        let incremental = apply(&mut session, &mut snapshot, &edit);
        let report = session.report().clone();
        assert_eq!(report.computed_by_kind.get("clash-set"), Some(&1), "{report:?}");
        assert_eq!(report.computed_by_kind.get("probe"), None, "{report:?}");
        assert_eq!(report.computed_by_kind.get("solid"), None, "{report:?}");
        assert_eq!(incremental, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn moving_a_beam_rebuilds_its_probe_and_the_sets_that_pick_it_and_moves_the_clash() {
        let mut snapshot = frame();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        let before = session.inference().clone();
        assert!(clashes(&before, "cs-structure").contains(&("b-2".to_string(), "w-1".to_string())), "{:?}", clashes(&before, "cs-structure"));
        let away = Axis::Line { start: Point2 { x: 1.0, y: 9.0 }, end: Point2 { x: 5.0, y: 9.0 } };
        let edit = ModelDiff::beams("b-2", Entry::Patched(BeamPatch { axis: Some(away), ..Default::default() }));
        let incremental = apply(&mut session, &mut snapshot, &edit);
        let report = session.report().clone();
        assert_eq!(report.computed_by_kind.get("probe"), Some(&1), "one probe is rebuilt: {report:?}");
        assert!(report.computed_by_kind.get("clash-set").copied().unwrap_or(0) >= 2, "{report:?}");
        assert!(!clashes(&incremental, "cs-structure").contains(&("b-2".to_string(), "w-1".to_string())));
        assert_eq!(incremental, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn deleting_the_last_clash_set_and_rule_removes_their_nodes_and_entries() {
        let mut snapshot = frame();
        let mut session = ModelInferenceSession::new();
        settle(&mut session, &snapshot);
        snapshot.clash_sets.cold_clear();
        snapshot.rules.cold_clear();
        let after = session.refresh(&snapshot).clone();
        assert!(after.clash_sets.is_empty() && after.rule_results.is_empty());
        assert_eq!(after, ModelInference::infer(&snapshot).expect("infers"));
    }

    #[test]
    fn the_plan_is_topological_and_names_only_planned_parents_for_the_coordination_selections() {
        let snapshot = frame();
        for wanted in [semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::CLASHES, semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::RULES, semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::CLASHES | semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::RULES] {
            let steps = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::plan::build(&snapshot, semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::kinds::closure(wanted));
            let mut seen = std::collections::BTreeSet::new();
            for step in &steps {
                assert!(step.parents.iter().all(|parent| seen.contains(parent)), "{:?} names a parent that is not planned before it", step.key);
                seen.insert(step.key.clone());
            }
            assert!(steps.iter().any(|step| matches!(step.key, ModelNode::ClashSet(_))) == (wanted & kinds::CLASHES != 0));
        }
    }
}

/// 🧮️ The cost of syncing an unchanged document is the same for a tiny and a large model: no snapshot compare and no snapshot clone, counted by the session's own report.
#[test]
fn syncing_the_settled_revision_costs_the_same_for_a_small_and_a_large_model() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::SnapshotStamp;
    let costs: Vec<(usize, usize, usize, bool)> = [(1, 2), (12, 12)].into_iter().map(|(rows, columns)| {
        let snapshot = big_model(rows, columns, 0);
        let mut session = ModelInferenceSession::new();
        let stamp = Some(SnapshotStamp([9; 32]));
        session.try_sync_at(stamp, &snapshot).expect("the first sync walks the plan");
        let mut worst = (0, 0, 0, true);
        for _ in 0..5 {
            session.try_sync_at(stamp, &snapshot).expect("syncs");
            let report = session.report();
            worst = (worst.0.max(report.compared), worst.1.max(report.cloned), worst.2.max(report.computed), worst.3 && report.gated);
        }
        take_computed();
        take_hashed();
        (snapshot.walls.len(), worst.0, worst.1, worst.3 && worst.2 == 0)
    }).collect();
    assert!(costs[0].0 < 10 && costs[1].0 > 300, "{costs:?}");
    assert_eq!((costs[0].1, costs[0].2, costs[0].3), (0, 0, true), "{costs:?}");
    assert_eq!((costs[1].1, costs[1].2, costs[1].3), (costs[0].1, costs[0].2, costs[0].3), "the cost does not grow with the model: {costs:?}");
}

mod demand {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, Demand, ModelInferenceSession, ModelNode, NodeKind, SnapshotStamp};
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_hashed;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::parse_dsl;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Opening, Wall};
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::ceilings_roofs_openings::OpeningPatch;
    use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::walls_and_curtain_walls::WallPatch;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
    use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2};
    use protocol::Inference;
    use std::collections::BTreeMap;

    static LAW: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🎯️demand/🔣️.json"));

    fn law() -> serde_json::Value {
        serde_json::from_str(*LAW).expect("the law decodes")
    }

    fn strings(value: &serde_json::Value) -> Vec<String> {
        value.as_array().expect("a list").iter().map(|item| item.as_str().expect("a name").to_string()).collect()
    }

    fn kind(name: &str) -> NodeKind {
        NodeKind::ALL.into_iter().find(|kind| kind.name() == name).expect("a known kind")
    }

    fn moved(snapshot: &ModelSnapshot, id: &str, dx: f64, dy: f64) -> ModelDiff {
        let at = |p: &Point2| Point2 { x: p.x + dx, y: p.y + dy };
        let axis = match &snapshot.walls[id].axis {
            Axis::Line { start, end } => Axis::Line { start: at(start), end: at(end) },
            Axis::Arc { start, end, bulge } => Axis::Arc { start: at(start), end: at(end), bulge: *bulge },
        };
        ModelDiff::walls(id, Entry::Patched(WallPatch { axis: Some(axis), ..Default::default() }))
    }

    fn revision(n: usize) -> SnapshotStamp {
        let mut bytes = [0; 32];
        bytes[..8].copy_from_slice(&(n as u64).to_le_bytes());
        SnapshotStamp(bytes)
    }

    fn drain(session: &mut ModelInferenceSession, stamp: SnapshotStamp, snapshot: &ModelSnapshot, computed: &mut BTreeMap<&'static str, usize>) {
        let mut slices = 0;
        while session.open_progress().is_some() {
            session.try_toward(Some(stamp), snapshot, &Demand::all(), 7).expect("slices");
            for (kind, count) in &session.report().computed_by_kind {
                *computed.entry(*kind).or_insert(0) += count;
            }
            slices += 1;
            assert!(slices < 100_000, "the background run ends");
        }
    }

    /// 🎲️ Any sequence of edits, undos, partial demands and interrupted background slices ends at the from-scratch inference, and what was demanded is current at once.
    #[test]
    fn any_edit_sequence_under_demand_equals_a_fresh_inference() {
        let start: ModelSnapshot = semio_framework_pack_json::from_json_str(*super::FULL, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the house decodes");
        let wall: Wall = start.walls["w-free"].clone();
        let window: Opening = start.openings["o-win-1"].clone();
        for seed in 1..=4u64 {
            let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut random = |below: usize| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state % below as u64) as usize
            };
            let mut snapshot = start.clone();
            let mut history = vec![snapshot.clone()];
            let mut added: Vec<String> = Vec::new();
            let mut session = ModelInferenceSession::new();
            session.try_sync_at(Some(revision(0)), &snapshot).expect("settles");
            for step in 1..=30usize {
                let ids: Vec<String> = snapshot.walls.keys().cloned().collect();
                let diff = match random(7) {
                    0 | 1 => Some(moved(&snapshot, &ids[random(ids.len())], (random(5) as f64 - 2.0) * 0.25, (random(5) as f64 - 2.0) * 0.25)),
                    2 => {
                        let id = format!("x-{step}");
                        let (x, y) = (random(8) as f64, random(6) as f64);
                        added.push(id.clone());
                        Some(ModelDiff::walls(&id, Entry::Created(Wall { axis: Axis::Line { start: Point2 { x, y }, end: Point2 { x: x + 2.0, y } }, ..wall.clone() })))
                    }
                    3 => added.iter().position(|id| snapshot.walls.contains_key(id)).map(|at| ModelDiff::walls(&added.remove(at), Entry::Deleted)),
                    4 => Some(if snapshot.openings.contains_key("o-win-1") {
                        ModelDiff::openings("o-win-1", Entry::Patched(OpeningPatch { offset: Some(0.5 + random(8) as f64 * 0.5), ..Default::default() }))
                    } else {
                        ModelDiff::openings("o-win-1", Entry::Created(window.clone()))
                    }),
                    5 => Some(if snapshot.openings.contains_key("o-win-1") { ModelDiff::openings("o-win-1", Entry::Deleted) } else { ModelDiff::openings("o-win-1", Entry::Created(window.clone())) }),
                    _ => None,
                };
                match diff {
                    Some(diff) => {
                        snapshot = protocol::apply_diff_cold(&diff, &snapshot).expect("applies");
                        session.record(diff);
                    }
                    None => snapshot = history[random(history.len())].clone(),
                }
                history.push(snapshot.clone());
                let stamp = revision(step);
                let demand = match random(3) {
                    0 => Demand::of(kinds::LAYOUTS | kinds::FRAMES).with(ModelNode::View("v-plan-st-ground".into())),
                    1 => Demand::of(kinds::SOLIDS),
                    _ => Demand::of(kinds::SCHEDULES),
                };
                assert!(session.try_toward(Some(stamp), &snapshot, &demand, usize::MAX).expect("demands"), "seed {seed} step {step}");
                let fresh = ModelInference::infer(&snapshot).expect("infers");
                if demand.kinds & kinds::LAYOUTS != 0 {
                    assert_eq!(session.inference().wall_layout, fresh.wall_layout, "seed {seed} step {step}");
                    assert_eq!(session.inference().opening_frames, fresh.opening_frames, "seed {seed} step {step}");
                    assert_eq!(session.inference().view_linework.get("v-plan-st-ground"), fresh.view_linework.get("v-plan-st-ground"), "seed {seed} step {step}");
                } else if demand.kinds & kinds::SOLIDS != 0 {
                    assert_eq!(session.inference().element_solids, fresh.element_solids, "seed {seed} step {step}");
                } else {
                    assert_eq!(session.inference().schedules, fresh.schedules, "seed {seed} step {step}");
                }
                match random(4) {
                    0 => {
                        drain(&mut session, stamp, &snapshot, &mut BTreeMap::new());
                        assert_eq!(session.inference(), &fresh, "seed {seed} step {step}");
                    }
                    1 => {
                        session.try_toward(Some(stamp), &snapshot, &Demand::all(), 1 + random(20)).expect("an interrupted slice");
                    }
                    2 => {
                        session.try_sync_at(Some(stamp), &snapshot).expect("a full run");
                        assert_eq!(session.inference(), &fresh, "seed {seed} step {step}");
                    }
                    _ => {}
                }
            }
            drain(&mut session, revision(30), &snapshot, &mut BTreeMap::new());
            assert_eq!(session.inference(), &ModelInference::infer(&snapshot).expect("infers"), "seed {seed}");
        }
    }

    #[test]
    fn background_leaves_unopened_drawings_for_explicit_demand() {
        let fixture = law();
        let sequence = &fixture["background"];
        let shown_view = sequence["shown"]["view"].as_str().expect("a shown view");
        let shown_storey = sequence["shown"]["storey"].as_str().expect("a shown storey");
        let later_view = sequence["later"]["view"].as_str().expect("a second view");
        let later_storey = sequence["later"]["storey"].as_str().expect("a second storey");
        let sheet = sequence["sheet"].as_str().expect("a sheet");
        let schedule = sequence["schedule"].as_str().expect("a schedule");
        let on_screen = Demand::plan(shown_view, shown_storey);
        let mut snapshot = parse_dsl(semio_s_artifact_bim_model_examples::examples::house::PRIMARY_TEXT).expect("the house parses");
        let mut session = ModelInferenceSession::new();
        session.prefer(&on_screen);
        let wall = fixture["edit"]["wall"].as_str().expect("a wall");
        let [dx, dy] = std::array::from_fn(|i| fixture["edit"]["shift"][i].as_f64().expect("a displacement"));

        for step in 0..=2 {
            if step > 0 {
                let edit = moved(&snapshot, wall, dx, dy);
                snapshot = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
                session.record(edit);
                let spent = session.computed_total();
                assert!(session.step_background(revision(step - 1).0, &snapshot, false).expect("stops the superseded revision").is_none());
                assert_eq!(session.computed_total(), spent);
            }
            let stamp = revision(step);
            assert!(session.try_toward(Some(stamp), &snapshot, &on_screen, usize::MAX).expect("draws the mounted plan"));
            let mut first = true;
            let mut finished = false;
            for _ in 0..fixture["guard"]["turns"].as_u64().expect("a slice limit") {
                let more = session.step_background(stamp.0, &snapshot, std::mem::take(&mut first)).expect("checks the model");
                let computed = &session.report().computed_by_kind;
                assert!(!["plan", "view", "sheet", "schedule"].iter().any(|kind| computed.contains_key(kind)), "{computed:?}");
                if more.is_none() {
                    finished = true;
                    break;
                }
            }
            assert!(finished && session.check_progress().is_none(), "checks finish while hidden drawings remain open");
            let inference = session.inference();
            assert_eq!(inference.plan_linework.keys().map(String::as_str).collect::<Vec<_>>(), [shown_storey]);
            assert_eq!(inference.view_linework.keys().map(String::as_str).collect::<Vec<_>>(), [shown_view]);
            assert!(inference.sheet_layouts.is_empty() && inference.schedules.is_empty());
        }

        let stamp = revision(2);
        let cold = ModelInference::infer(&snapshot).expect("a full fresh inference");
        assert!(session.try_toward(Some(stamp), &snapshot, &Demand::plan(later_view, later_storey), usize::MAX).expect("draws the newly opened plan"));
        assert_eq!(&session.inference().view_linework[later_view], &cold.view_linework[later_view]);
        assert_eq!(&session.inference().plan_linework[later_storey], &cold.plan_linework[later_storey]);
        assert!(session.try_toward(Some(stamp), &snapshot, &Demand::sheet(sheet), usize::MAX).expect("draws the newly opened sheet"));
        assert_eq!(&session.inference().sheet_layouts[sheet], &cold.sheet_layouts[sheet]);
        for view in strings(&sequence["sheetViews"]) {
            assert_eq!(&session.inference().view_linework[&view], &cold.view_linework[&view]);
        }
        assert!(session.inference().schedules.is_empty());
        assert!(session.try_toward(Some(stamp), &snapshot, &Demand::schedule(Some(schedule)), usize::MAX).expect("draws the newly opened schedule"));
        assert_eq!(&session.inference().schedules[schedule], &cold.schedules[schedule]);
        assert_eq!(session.try_sync_at(Some(stamp), &snapshot).expect("reads every drawing for export"), &cold);
    }

    /// 📤️ Whoever writes a file or checks the model reads through a full run, which misses no kind a partial demand left out.
    #[test]
    fn a_full_read_after_a_partial_demand_misses_no_kind() {
        let house = parse_dsl(semio_s_artifact_bim_model_examples::examples::house::PRIMARY_TEXT).expect("the house parses");
        let diff = moved(&house, "w-g-cross", 0.0, 0.05);
        let after = protocol::apply_diff_cold(&diff, &house).expect("applies");
        let fresh = ModelInference::infer(&after).expect("infers");
        for refresh in [false, true] {
            let mut session = ModelInferenceSession::new();
            session.try_sync_at(Some(revision(0)), &house).expect("settles");
            session.record(diff.clone());
            session.try_toward(Some(revision(1)), &after, &Demand::of(kinds::LAYOUTS), usize::MAX).expect("demands");
            assert!(session.open_progress().is_some() && session.inference() != &fresh, "the rest is still open");
            let full = if refresh { session.try_refresh(&after) } else { session.try_sync(&after) };
            assert_eq!(full.expect("reads everything"), &fresh);
            assert!(session.open_progress().is_none());
        }
    }

    /// ✋️ An edit recorded while a run is open changes the held snapshot, so the rendered revision cannot be finished or read until a render has taken the edit in; a finished run holds the values of its revision and stays readable.
    #[test]
    fn an_edit_between_two_slices_makes_an_open_run_unreadable_until_the_next_render() {
        let house = parse_dsl(semio_s_artifact_bim_model_examples::examples::house::PRIMARY_TEXT).expect("the house parses");
        let first = moved(&house, "w-g-cross", 0.0, 0.05);
        let edited = protocol::apply_diff_cold(&first, &house).expect("applies");
        let second = moved(&edited, "w-g-cross", 0.0, 0.05);
        let again = protocol::apply_diff_cold(&second, &edited).expect("applies");
        let shown = Demand::of(kinds::LAYOUTS);
        let mut session = ModelInferenceSession::new();
        session.try_sync_at(Some(revision(0)), &house).expect("settles");
        session.record(first.clone());
        session.try_toward(Some(revision(1)), &edited, &shown, usize::MAX).expect("renders");
        session.record_rendered_revision(revision(1).0);
        assert!(session.open_progress().is_some() && session.has_rendered_revision(revision(1).0));
        session.record(second.clone());
        assert!(!session.has_rendered_revision(revision(1).0), "a read would finish revision 1 over the edited model");
        session.try_toward(Some(revision(2)), &again, &shown, usize::MAX).expect("renders");
        session.record_rendered_revision(revision(2).0);
        assert!(session.has_rendered_revision(revision(2).0));
        drain(&mut session, revision(2), &again, &mut BTreeMap::new());
        assert_eq!(session.inference(), &ModelInference::infer(&again).expect("infers"));
        session.record(first);
        assert!(session.has_rendered_revision(revision(2).0), "nothing is left to compute");
        assert_eq!(session.inference(), &ModelInference::infer(&again).expect("infers"));
    }

    /// 🧮️ A background run that stops at the checks never finishes the whole graph. A moved wall still hashes only what it reaches, exactly as on a session whose run did finish.
    #[test]
    fn one_wall_edit_after_an_unfinished_run_hashes_only_its_dependants() {
        let house = parse_dsl(semio_s_artifact_bim_model_examples::examples::house::PRIMARY_TEXT).expect("the house parses");
        let checks = Demand::checks();
        let mut open = ModelInferenceSession::new();
        take_hashed();
        open.try_toward(Some(revision(0)), &house, &checks, usize::MAX).expect("checks");
        let first = take_hashed();
        assert!(open.open_progress().is_some(), "the drawings nobody shows stay open");
        let mut whole = ModelInferenceSession::new();
        whole.try_sync_at(Some(revision(0)), &house).expect("settles");
        let mut snapshot = house;
        for (at, shift) in [0.05, -0.05].into_iter().enumerate() {
            let diff = moved(&snapshot, "w-g-cross", 0.0, shift);
            snapshot = protocol::apply_diff_cold(&diff, &snapshot).expect("applies");
            let hashed = [&mut open, &mut whole].map(|session| {
                session.record(diff.clone());
                take_hashed();
                session.try_toward(Some(revision(at + 1)), &snapshot, &checks, usize::MAX).expect("checks");
                take_hashed()
            });
            assert_eq!(hashed[0], hashed[1], "edit {at}");
            assert!(hashed[0] < first, "edit {at}: {} of {first} hashed", hashed[0]);
        }
    }

    /// 🧮️ One dragged wall of the example house: the plan window computes at most the walls within two touches and what hangs on them; the background run computes the rest once.
    #[test]
    fn one_wall_edit_on_the_house_computes_the_neighbourhood_first_and_nothing_twice() {
        let law = law();
        let house = parse_dsl(semio_s_artifact_bim_model_examples::examples::house::PRIMARY_TEXT).expect("the house parses");
        let id = law["edit"]["wall"].as_str().expect("a wall");
        let (dx, dy) = (law["edit"]["shift"][0].as_f64().expect("x"), law["edit"]["shift"][1].as_f64().expect("y"));
        let diff = moved(&house, id, dx, dy);
        let after = protocol::apply_diff_cold(&diff, &house).expect("applies");
        let walls = strings(&law["edit"]["reach"]);
        let hosted = house.openings.values().filter(|opening| walls.contains(&opening.host)).count();
        let kinds_mask = strings(&law["plan"]["kinds"]).iter().fold(0, |mask, name| mask | kind(name).bit());
        let demand = Demand::of(kinds_mask).with(ModelNode::View(law["plan"]["view"].as_str().expect("a view").into()));
        for (name, required) in law["plan"]["requires"].as_object().expect("requirements") {
            let listed = kind(name).requires().iter().map(|kind| kind.name().to_string()).filter(|required_name| law["plan"]["requires"].get(required_name).is_some()).collect::<Vec<_>>();
            assert_eq!(listed, strings(required), "{name}");
        }
        let mut twin = ModelInferenceSession::new();
        twin.try_sync_at(Some(revision(0)), &house).expect("settles");
        twin.try_update(&after, &diff).expect("updates");
        let whole = twin.report().computed_by_kind.clone();
        let mut session = ModelInferenceSession::new();
        session.try_sync_at(Some(revision(0)), &house).expect("settles");
        session.record(diff);
        assert!(session.try_toward(Some(revision(1)), &after, &demand, usize::MAX).expect("demands"));
        let mut computed = session.report().computed_by_kind.clone();
        for name in strings(&law["plan"]["untouched"]) {
            assert_eq!(computed.get(kind(&name).name()), None, "{name}: {computed:?}");
        }
        assert!(computed.get("wall-layout").copied().unwrap_or(0) <= walls.len(), "{computed:?}");
        assert!(computed.get("opening-frame").copied().unwrap_or(0) <= hosted, "{computed:?}");
        assert!(computed.get("view").copied().unwrap_or(0) <= 1, "{computed:?}");
        assert!(session.open_progress().is_some());
        drain(&mut session, revision(1), &after, &mut computed);
        assert_eq!(computed, whole, "the demanded run and its slices compute exactly what one full update computes");
        assert_eq!(session.inference(), twin.inference());
        assert_eq!(session.inference(), &ModelInference::infer(&after).expect("infers"));
    }
}

mod declared {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
    use protocol::Inference;

    static FULL: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/🏗️ifc/🏠️house/📸️snapshot/🔣️.json"));
    static LAW: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🪢️declared-reads/🔣️.json"));

    fn apply(document: &mut serde_json::Value, edit: &serde_json::Value) {
        let (last, path) = edit["at"].as_array().expect("a path").split_last().expect("a key");
        let mut at = document;
        for key in path {
            at = &mut at[key.as_str().expect("a name")];
        }
        at[last.as_str().expect("a name")] = edit["to"].clone();
    }

    fn decoded(document: &serde_json::Value) -> ModelSnapshot {
        from_json_str(&document.to_string(), JsonMemberPolicy::Reject).expect("the model decodes")
    }

    /// 🪢️ LAW: after one edit of anything a node reads, and after its undo, the incremental inference equals the cold one.
    #[test]
    fn an_edit_of_anything_a_node_reads_ends_at_the_cold_inference() {
        let law: serde_json::Value = serde_json::from_str(*LAW).expect("the law decodes");
        for case in law["cases"].as_array().expect("cases") {
            let name = case["name"].as_str().expect("a name");
            let mut document: serde_json::Value = serde_json::from_str(*FULL).expect("the house is json");
            for edit in case["seed"].as_array().expect("a seed") {
                apply(&mut document, edit);
            }
            let start = decoded(&document);
            let mut history = vec![(ModelInference::infer(&start).expect("infers"), start)];
            let mut session = ModelInferenceSession::new();
            session.sync(&history[0].1);
            assert_eq!(session.inference(), &history[0].0, "{name}: the first run");
            for edit in case["edits"].as_array().expect("edits") {
                apply(&mut document, edit);
                let snapshot = decoded(&document);
                let cold = ModelInference::infer(&snapshot).expect("infers");
                if case["changes"].as_bool().expect("a flag") {
                    assert!(cold != history[history.len() - 1].0, "{name}: the edit changes nothing");
                }
                session.sync(&snapshot);
                assert_eq!(session.inference(), &cold, "{name}: the edit");
                history.push((cold, snapshot));
            }
            for (cold, snapshot) in history.iter().rev().skip(1) {
                session.sync(snapshot);
                assert_eq!(session.inference(), cold, "{name}: the undo");
            }
        }
    }
}
