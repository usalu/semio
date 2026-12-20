extern crate semio_framework_schema as framework_schema;
use pack::snapshot::ArtifactDsl;
use semio_s_artifact_process_process3d_mutations::{insert_step_mutations, remove_step_mutations};
use semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::plate_document;
use semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document;
use semio_s_artifact_process_process3d_model::*;
use semio_s_artifact_process_process3d_model::{snapshot::MachineCatalog, snapshot::ProcessStep, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;

//#region 🔖️ExampleFixtures

#[semio_framework_async_macros::async_test]
async fn replacing_artifact_snapshot_restores_the_composed_working_scene() {
    let document = plate_document();
    let mut artifact = Process3dArtifact::from_snapshot(default_document());
    artifact.set_snapshot(document.clone());
    assert_eq!(artifact.to_snapshot(), document);
}
/// 🧭️ Every `step.origin` on a document must name a machine+capability that actually exists in
/// that document's own `workshop` — the mutations' only source of truth for legal origins.
fn assert_origins_resolve(document: &semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot) {
    for step in &document.step_payloads {
        let origin = step.origin.as_ref().unwrap_or_else(|| panic!("step {:?} is missing its origin", step.id));
        let machine = document.workshop.machines.iter().find(|m| m.id == origin.machine_id).unwrap_or_else(|| panic!("step {:?} references unknown machine {:?}", step.id, origin.machine_id));
        assert!(machine.capabilities.iter().any(|c| c.id == origin.capability_id), "step {:?} references unknown capability {:?} on machine {:?}", step.id, origin.capability_id, machine.id);
    }
}

#[semio_framework_async_macros::async_test]
async fn default_document_parses_timber_example() {
    let document = default_document();
    assert!(!document.steps.child_id.is_empty());

    let printed = document.print_dsl();
    let round_tripped = <semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot as ArtifactDsl>::parse_dsl(&printed).expect("timber fixture round trip");
    assert_eq!(round_tripped, document, "timber fixture must round-trip through print_dsl/parse_dsl unchanged");

    match &document.stock_payload.solid {
        semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::Box { width, depth, height } => {
            assert!((*width - 3.0).abs() < 1e-9, "timber beam width should be 3.0m, got {width}");
            assert!((*depth - 0.2).abs() < 1e-9, "timber beam depth should be 0.2m, got {depth}");
            assert!((*height - 0.3).abs() < 1e-9, "timber beam height should be 0.3m, got {height}");
        }
        other => panic!("expected timber beam stock to be a non-degenerate Box, got {other:?}"),
    }

    let expected_ids = ["crosscut", "lap-joint-cut", "dowel-drill", "dowel-attach"];
    assert_eq!(document.step_payloads.len(), expected_ids.len(), "timber joinery timeline should have {} steps", expected_ids.len());
    for (step, expected_id) in document.step_payloads.iter().zip(expected_ids.iter()) {
        assert_eq!(&step.id, expected_id);
        assert!(step.enabled, "step {:?} should be enabled", step.id);
    }
    assert_origins_resolve(&document);
}

#[semio_framework_async_macros::async_test]
async fn plate_document_parses_and_round_trips() {
    let document = plate_document();
    assert!(!document.steps.child_id.is_empty());

    let printed = document.print_dsl();
    let round_tripped = <semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot as ArtifactDsl>::parse_dsl(&printed).expect("plate fixture round trip");
    assert_eq!(round_tripped, document, "plate fixture must round-trip through print_dsl/parse_dsl unchanged");

    match &document.stock_payload.solid {
        semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::Box { width, depth, height } => {
            assert!((*width - 1.2).abs() < 1e-9, "plate width should be 1.2m, got {width}");
            assert!((*depth - 0.8).abs() < 1e-9, "plate depth should be 0.8m, got {depth}");
            assert!((*height - 0.02).abs() < 1e-9, "plate height should be 0.02m, got {height}");
        }
        other => panic!("expected plate stock to be a non-degenerate Box, got {other:?}"),
    }

    assert_eq!(document.step_payloads.len(), 4, "drilled plate timeline should have 4 holes");
    for (index, step) in document.step_payloads.iter().enumerate() {
        assert_eq!(step.id, format!("drill-{}", index + 1));
        assert!(step.enabled, "step {:?} should be enabled", step.id);
        assert!(matches!(step.measure, semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::Drill { .. }), "plate step {:?} should be a Drill measure", step.id);
    }
    assert_origins_resolve(&document);
}
//#endregion 🔖️ExampleFixtures

//#region 🔖️GenericCatalog
mod generic_catalog_tests {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{CatalogText, ParameterUnit, RuleOperand};

    #[semio_framework_async_macros::async_test]
    async fn the_default_workshop_installs_no_machines() {
        assert!(Workshop::default().machines.is_empty());
    }

    #[semio_framework_async_macros::async_test]
    async fn the_generic_catalog_carries_saw_drill_and_attacher() {
        let machines = GenericCatalog.machines();
        let ids: Vec<&str> = machines.iter().map(|machine| machine.id.as_str()).collect();
        assert_eq!(ids, ["saw", "drill", "attacher"]);
        let capabilities: Vec<&str> = machines.iter().flat_map(|machine| machine.capabilities.iter().map(|capability| capability.id.as_str())).collect();
        assert_eq!(capabilities, ["cut", "drill", "attach"]);
    }

    #[semio_framework_async_macros::async_test]
    async fn every_machine_and_capability_id_is_unique() {
        let machines = GenericCatalog.machines();
        let mut machine_ids: Vec<&str> = machines.iter().map(|machine| machine.id.as_str()).collect();
        machine_ids.sort_unstable();
        machine_ids.dedup();
        assert_eq!(machine_ids.len(), machines.len(), "duplicate machine id in the generic catalog");
        for machine in &machines {
            let mut capability_ids: Vec<&str> = machine.capabilities.iter().map(|capability| capability.id.as_str()).collect();
            capability_ids.sort_unstable();
            capability_ids.dedup();
            assert_eq!(capability_ids.len(), machine.capabilities.len(), "duplicate capability id on machine {}", machine.id);
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn every_recipe_and_rule_parameter_resolves_with_a_matching_unit() {
        for machine in GenericCatalog.machines() {
            for capability in &machine.capabilities {
                for (name, unit) in capability.recipe.parameter_requirements() {
                    let parameter = capability.parameters.iter().find(|parameter| parameter.id == name).unwrap_or_else(|| panic!("{}.{}: recipe references unknown parameter '{name}'", machine.id, capability.id));
                    assert_eq!(parameter.unit, unit, "{}.{}: parameter '{name}' has the wrong unit", machine.id, capability.id);
                }
                for parameter in &capability.parameters {
                    assert!(parameter.min <= parameter.value && parameter.value <= parameter.max && parameter.step > 0.0, "{}.{}: parameter '{}' leaves its range", machine.id, capability.id, parameter.id);
                    assert_eq!(parameter.unit, ParameterUnit::Length);
                }
                for rule in &capability.rules {
                    for operand in [&rule.left, &rule.right] {
                        if let RuleOperand::Parameter { id } = operand {
                            assert!(capability.parameters.iter().any(|parameter| &parameter.id == id), "{}.{}: rule '{}' references unknown parameter '{id}'", machine.id, capability.id, rule.id);
                        }
                    }
                }
            }
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn every_catalog_text_resolves_in_english_and_german() {
        use semio_ui_locale::Locale;
        let texts = |text: &CatalogText| [text.resolve(Locale::En).to_owned(), text.resolve(Locale::De).to_owned()];
        for machine in GenericCatalog.machines() {
            for text in [&machine.label, &machine.description] {
                assert!(texts(text).iter().all(|text| !text.is_empty()));
            }
            for capability in &machine.capabilities {
                for text in [&capability.label, &capability.description].into_iter().chain(capability.parameters.iter().map(|parameter| &parameter.label)) {
                    let [en, de] = texts(text);
                    assert!(!en.is_empty() && !de.is_empty());
                }
            }
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn machines_round_trip_json() {
        let machines = GenericCatalog.machines();
        let json = semio_framework_pack_json::to_json_string(&machines);
        let parsed: Vec<WorkshopMachine> = semio_framework_pack_json::from_json_str(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("deserialize");
        assert_eq!(parsed, machines);
    }

    #[semio_framework_async_macros::async_test]
    async fn catalog_has_generic_identity() {
        let catalog = GenericCatalog;
        assert_eq!(catalog.catalog_id(), "geometry");
        assert_eq!(catalog.label(), &CatalogText::new("Geometry", "Geometrie"));
        assert_eq!(catalog.icon_id(), "shapes");
    }
}
//#endregion 🔖️GenericCatalog
//#region 🔖️DocumentHelpers
fn timeline_fixture() -> semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot {
    use semio_s_artifact_process_process3d_model::{snapshot::Pose, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::ProcessWorkingScene, snapshot::Stock, snapshot::WorkingSolid, snapshot::Workshop};
    let step = |id: &str| ProcessStep { input: String::new(), id: id.into(), label: id.into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.01, depth: 0.05, pose: Pose::default() } };
    let scene = ProcessWorkingScene { stock: Stock { material: None, id: "stock".into(), label: "Stock".into(), solid: WorkingSolid::Box { width: 1.0, depth: 0.5, height: 0.25 }, pose: Pose::default() }, steps: vec![step("a"), step("b"), step("c"), step("d")] };
    semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, Workshop::default())
}

fn new_step() -> ProcessStep {
    use semio_s_artifact_process_process3d_model::{snapshot::Pose, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::WorkingSolid};
    ProcessStep { input: String::new(), id: "e".into(), label: "e".into(), enabled: true, origin: None, measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.01, depth: 0.2, height: 0.2 }, pose: Pose::default() } }
}

/// 👁️ The viewer's cursor is a COUNT of resolved steps (`replay_process` slices `step_payloads[..limit]`), so a
/// step added at cursor `c` must land AT index `c` and the viewer's cursor move to `c + 1` — the only pairing under
/// which the step the user just added is the one that becomes visible. The document carries no cursor at all.
#[semio_framework_async_macros::async_test]
async fn inserting_a_step_at_the_cursor_makes_that_step_the_newly_resolved_one() {
    use semio_s_artifact_process_process3d_mutations::Process3dMutation;
    let fixture = timeline_fixture();
    let operations = insert_step_mutations(&fixture, new_step(), Some(2));
    assert_eq!(operations.len(), 1, "the cursor is view state: inserting a step is ONE document mutation");
    match &operations[0] {
        Process3dMutation::CreateStep(create) => assert_eq!(create.index, 2, "the new step must land at the cursor, not past it"),
        other => panic!("expected CreateStep, got {other:?}"),
    }
    assert_eq!(process3d_cursor_after_insert(&fixture, Some(2)), Some(3), "the viewer's cursor advances past the step just added");
    assert_eq!(process3d_cursor_after_insert(&fixture, Some(9)), Some(5), "a cursor past the timeline clamps to its end first");
}

#[semio_framework_async_macros::async_test]
async fn inserting_a_step_with_no_cursor_appends_and_leaves_the_cursor_unset() {
    use semio_s_artifact_process_process3d_mutations::Process3dMutation;
    let fixture = timeline_fixture();
    let operations = insert_step_mutations(&fixture, new_step(), None);
    match &operations[..] {
        [Process3dMutation::CreateStep(create)] => assert_eq!(create.index, 4),
        other => panic!("expected one CreateStep, got {other:?}"),
    }
    assert_eq!(process3d_cursor_after_insert(&fixture, None), None);
}

/// 👣️ Deleting the first UNRESOLVED step (index == cursor) leaves the resolved prefix untouched, so the viewer's
/// cursor must not move; only a deletion strictly inside the prefix pulls it back.
#[semio_framework_async_macros::async_test]
async fn removing_a_step_only_pulls_the_cursor_back_when_the_step_was_inside_the_resolved_prefix() {
    let fixture = timeline_fixture();
    assert_eq!(remove_step_mutations(&fixture, "c").expect("step c exists").len(), 1);
    assert_eq!(process3d_cursor_after_remove(&fixture, "c", Some(2)), Some(2), "deleting the first unresolved step must not move the cursor");
    assert_eq!(process3d_cursor_after_remove(&fixture, "b", Some(2)), Some(1));
    assert_eq!(process3d_cursor_after_remove(&fixture, "b", None), None);
    assert!(remove_step_mutations(&fixture, "missing").is_none(), "an unknown id yields no operations at all");
}
//#endregion 🔖️DocumentHelpers
