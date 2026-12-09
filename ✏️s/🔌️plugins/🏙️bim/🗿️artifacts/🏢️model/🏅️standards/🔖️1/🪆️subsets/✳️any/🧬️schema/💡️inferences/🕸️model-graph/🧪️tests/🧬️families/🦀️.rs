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
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_hashed;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{ModelInferenceSession, session};
use protocol::Inference;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::library::FamilyParameterPatch;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::site_and_spaces::ProjectPatch;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Profile;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_test_fixtures::fixture_text;

static FRAME: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🧬️families/🏛️frame/📸️snapshot/🔣️.json"));
static TABLE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🧬️families/🪑️table/📸️snapshot/🔣️.json"));

fn frame() -> ModelSnapshot {
    from_json_str((*FRAME), JsonMemberPolicy::Reject).expect("the frame decodes")
}

fn table() -> ModelSnapshot {
    from_json_str((*TABLE), JsonMemberPolicy::Reject).expect("the table decodes")
}

static FRAME_INFERRED: std::sync::LazyLock<ModelInference> = std::sync::LazyLock::new(|| ModelInference::infer(&frame()).expect("infers"));
static TABLE_INFERRED: std::sync::LazyLock<ModelInference> = std::sync::LazyLock::new(|| ModelInference::infer(&table()).expect("infers"));

fn settle(session: &mut ModelInferenceSession, snapshot: &ModelSnapshot) {
    session.update(snapshot, &ModelDiff::default());
}

fn volume(inference: &ModelInference, id: &str) -> f64 {
    inference.element_solids[id].volume
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-9 * want.abs().max(1.0), "{got} vs {want}");
}

const HEA_AREA: f64 = 2.0 * 0.2 * 0.01 + (0.19 - 2.0 * 0.01) * 0.0065;

#[test]
fn families_are_cache_transparent_warm_equals_cold_equals_uncached() {
    let snapshot = frame();
    let uncached = &*FRAME_INFERRED;
    assert_eq!(uncached.families.keys().collect::<Vec<_>>(), ["fam-hea", "fam-rhs", "fam-table"]);
    take_hashed();
    let mut session = ModelInferenceSession::new();
    let cold = session.refresh(&snapshot).clone();
    assert_eq!(session.report().computed_by_kind.get("family"), Some(&3), "one node per family: {:?}", session.report());
    assert_eq!(cold.families, uncached.families);
    let warm = session.refresh(&snapshot).clone();
    assert_eq!(session.report().computed, 0, "a second refresh is all cache hits");
    assert_eq!(warm, *uncached);
    assert_eq!(cold, *uncached);
}

#[test]
fn a_family_profile_is_what_the_solid_of_a_column_a_beam_and_a_railing_is_built_from() {
    let inference = &*FRAME_INFERRED;
    close(volume(inference, "col-hea"), HEA_AREA * 3.0);
    close(volume(inference, "col-plain"), 0.2 * 0.2 * 3.0);
    let mut plain = frame();
    plain.beam_types.get_mut("bt-rhs").expect("type").profile = Profile::Rectangle { width: 0.1, depth: 0.06 };
    plain.railings.get_mut("rail-rhs").expect("railing").profile = Profile::Rectangle { width: 0.1, depth: 0.06 };
    let mut by_shape = frame();
    by_shape.column_types.get_mut("ct-hea").expect("type").profile = Profile::IShape { width: 0.2, depth: 0.19, web: 0.0065, flange: 0.01 };
    let (reference, by_shape) = std::thread::scope(|scope| {
        let reference = scope.spawn(|| ModelInference::infer(&plain).expect("infers"));
        let by_shape = ModelInference::infer(&by_shape).expect("infers");
        (reference.join().expect("the plain reference infers"), by_shape)
    });
    close(volume(inference, "beam-rhs"), volume(&reference, "beam-rhs"));
    close(volume(inference, "rail-rhs"), volume(&reference, "rail-rhs"));
    assert!(volume(inference, "beam-rhs") > 0.0 && volume(inference, "rail-rhs") > 0.0);
    close(volume(inference, "col-hea"), volume(&by_shape, "col-hea"));
    close(inference.quantities.elements["col-hea"].gross_area, HEA_AREA);
}

#[test]
fn the_solid_follows_the_parameters_of_its_family_and_only_the_users_of_that_family_recompute() {
    let snapshot = frame();
    let mut session = ModelInferenceSession::new();
    settle(&mut session, &snapshot);
    let edit = ModelDiff::family_parameters("fam-hea.b", Entry::Patched(FamilyParameterPatch { value: Some("300 mm".into()), ..Default::default() }));
    let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
    let incremental = session.update(&after, &edit).clone();
    let report = session.report().clone();
    assert!(!report.gated, "{report:?}");
    assert_eq!(report.computed_by_kind.get("family"), Some(&1), "{report:?}");
    assert_eq!(report.computed_by_kind.get("solid"), Some(&1), "only the column that uses fam-hea: {report:?}");
    assert_eq!(report.computed_by_kind.get("wall-layout"), None);
    close(volume(&incremental, "col-hea"), (2.0 * 0.3 * 0.01 + (0.19 - 2.0 * 0.01) * 0.0065) * 3.0);
    assert_eq!(incremental, ModelInference::infer(&after).expect("infers"));
}

#[test]
fn an_edit_of_a_family_nothing_uses_recomputes_that_family_and_no_solid() {
    let snapshot = frame();
    let mut session = ModelInferenceSession::new();
    settle(&mut session, &snapshot);
    let edit = ModelDiff::family_parameters("fam-table.width", Entry::Patched(FamilyParameterPatch { value: Some("2 m".into()), ..Default::default() }));
    let after = protocol::apply_diff_cold(&edit, &snapshot).expect("applies");
    let incremental = session.update(&after, &edit).clone();
    let report = session.report().clone();
    assert_eq!(report.computed_by_kind.get("family"), Some(&1), "{report:?}");
    assert_eq!(report.computed_by_kind.get("solid"), None, "{report:?}");
    assert_eq!(incremental, ModelInference::infer(&after).expect("infers"));
}

#[test]
fn a_diff_the_graph_does_not_read_is_gated_and_computes_no_family() {
    let snapshot = frame();
    let mut session = ModelInferenceSession::new();
    settle(&mut session, &snapshot);
    let before = session.inference().clone();
    let renamed = ModelDiff { project: Some(ProjectPatch { name: Some("Renamed".into()), ..Default::default() }), ..Default::default() };
    let after = protocol::apply_diff_cold(&renamed, &snapshot).expect("applies");
    let served = session.update(&after, &renamed).clone();
    assert!(session.report().gated && session.report().computed == 0 && session.report().computed_by_kind.get("family").is_none(), "{:?}", session.report());
    assert_eq!(served, before);
}

#[test]
fn every_authored_input_of_a_family_recomputes_it_and_equals_a_fresh_inference() {
    let snapshot = frame();
    let mut session = ModelInferenceSession::new();
    settle(&mut session, &snapshot);
    let mut current = snapshot;
    let edits: Vec<Box<dyn Fn(&mut ModelSnapshot)>> = vec![
        Box::new(|model| model.family_parameters.get_mut("fam-rhs.depth").expect("depth").value = "80 mm".into()),
        Box::new(|model| model.family_solids.get_mut("s-rhs").expect("solid").visible = "false".into()),
        Box::new(|model| model.family_solids.get_mut("s-hea").expect("solid").material = "\"m-brick\"".into()),
        Box::new(|model| model.families.get_mut("fam-rhs").expect("family").name = "Renamed".into()),
        Box::new(|model| {
            model.materials.cold_remove("m-oak");
        }),
        Box::new(|model| {
            model.family_parameters.cold_remove("fam-table.width");
            model.family_solids.cold_remove("s-top");
        }),
    ];
    let stages: Vec<ModelSnapshot> = edits.iter().map(|edit| {
        edit(&mut current);
        current.clone()
    }).collect();
    let fresh: Vec<ModelInference> = std::thread::scope(|scope| {
        let runs: Vec<_> = stages.iter().map(|stage| scope.spawn(|| ModelInference::infer(stage).expect("infers"))).collect();
        runs.into_iter().map(|run| run.join().expect("the fresh reference infers")).collect()
    });
    for (index, (stage, fresh)) in stages.iter().zip(&fresh).enumerate() {
        let incremental = session.refresh(stage).clone();
        assert_eq!(incremental, *fresh, "edit {index}");
    }
    assert!(session.inference().families["fam-table"].parameters.is_empty());
}

#[test]
fn deleting_the_family_a_type_names_empties_the_solids_and_raises_a_dangling_reference() {
    let mut snapshot = frame();
    let mut session = ModelInferenceSession::new();
    settle(&mut session, &snapshot);
    snapshot.families.cold_remove("fam-hea");
    snapshot.family_parameters.cold_retain(|_, row| row.family != "fam-hea");
    snapshot.family_solids.cold_retain(|_, row| row.family != "fam-hea");
    let after = session.refresh(&snapshot).clone();
    assert!(!after.families.contains_key("fam-hea"));
    assert!(after.element_solids.get("col-hea").is_none_or(|solid| solid.is_empty()), "no outline, no solid");
    assert!(after.diagnostics.iter().any(|found| found.code.slug() == "reference.profile-family" && found.elements == ["ct-hea"] && found.missing == ["fam-hea"]), "{:?}", after.diagnostics);
    assert_eq!(after, ModelInference::infer(&snapshot).expect("infers"));
}

#[test]
fn a_family_that_is_no_profile_is_a_dangling_profile_too() {
    let mut snapshot = frame();
    snapshot.column_types.get_mut("ct-hea").expect("type").profile = Profile::Family { family: "fam-table".into() };
    let inference = ModelInference::infer(&snapshot).expect("infers");
    assert!(inference.diagnostics.iter().any(|found| found.code.slug() == "reference.profile-family" && found.missing == ["fam-table"]));
    assert!(inference.element_solids.get("col-hea").is_none_or(|solid| solid.is_empty()), "a furniture family has no outline");
}

#[test]
fn every_kind_of_fault_of_a_family_is_a_diagnostic_naming_the_family_and_the_part() {
    let inference = &*TABLE_INFERRED;
    let slugs: std::collections::BTreeSet<&str> = inference.diagnostics.iter().map(|found| found.code.slug()).filter(|slug| slug.starts_with("family.")).collect();
    for want in ["family.syntax", "family.kind", "family.cycle", "family.unknown", "family.division-by-zero", "family.negative", "family.dependency"] {
        assert!(slugs.contains(want), "{want} missing in {slugs:?}");
    }
    let cycle = inference.diagnostics.iter().find(|found| found.code.slug() == "family.cycle" && found.elements == ["fam-broken", "loop_a"]).expect("the cycle names the family and the parameter");
    assert_eq!(cycle.missing, ["loop_a", "loop_b"]);
    assert!(inference.diagnostics.iter().all(|found| !found.elements.iter().any(|id| id == "fam-table")), "a sound family raises nothing");
    assert!(inference.families["fam-table"].issues.is_empty());
}

#[test]
fn the_text_projection_of_the_families_is_the_oracle_table() {
    let inference = &*TABLE_INFERRED;
    let text = semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::inferences::families::metrics::table_json(&inference.families);
    let parsed: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(parsed.as_object().expect("object").len(), 5);
    close(parsed["fam-hea"]["outline_area"].as_f64().expect("area"), HEA_AREA);
    assert_eq!(parsed["fam-table"]["solids"]["s-shelf"]["visible"], false);
    let projected = semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::text::projection::encode_inference_projection_json(&table(), "families").expect("the families projection exists");
    assert_eq!(projected, text);
}
