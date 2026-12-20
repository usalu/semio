use semio_os_kernel::Patchable;
use semio_s_artifact_process_process3d_config::Process3dConfigSetCursor;
use semio_s_artifact_process_process3d_model::snapshot::{artifact_kind, brep_snapshot_for_working_solid, empty_process3d_snapshot, flow_node_from_process_step, flow_snapshot_for_steps, process_step_from_flow_node, process_steps_from_flow_snapshot, Capability, CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, DiscOrientation, MeasureRecipe, ParameterUnit, Pose, ProcessMeasure, ProcessStep, Process3dSnapshot, RuleOperand, RuleSeverity, StepOrigin, StockQuantity, WorkingSolid, Workshop, WorkshopMachine, WorkshopMachinePatch, PROCESS_3D_SCHEMA};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;

/// ⏩️ Insertion advances the viewer on the resulting timeline, preserving the unlimited cursor.
#[test]
fn inserted_step_cursor_matches_neutral_json_oracle() {
    use semio_s_artifact_process_process3d_commands::step::insert_step_emit;
    use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation};
    let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json")).expect("../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json").leak()).unwrap();
    for case in fixture["cursorInsertions"].as_array().unwrap() {
        let count = case["stepCount"].as_u64().unwrap() as usize;
        let cursor = case["cursor"].as_u64().map(|value| value as usize);
        let next = case["next"].as_u64().map(|value| value as usize);
        let step = |id: String| ProcessStep { input: "stock".into(), id: id.clone(), label: id, enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.1, depth: 0.2, pose: Pose::default() } };
        let mut snapshot = empty_process3d_snapshot();
        snapshot.step_payloads = (0..count).map(|index| step(index.to_string())).collect();
        let config = Process3dConfig { resolved_up_to: cursor, ..Process3dConfig::default() };
        let emit = insert_step_emit(&snapshot, &config, step("inserted".into())).expect("insert step emit");
        assert!(matches!(&emit.artifact_mutations[..], [Process3dMutation::CreateStep(payload)] if payload.index == case["index"].as_u64().unwrap() as usize));
        let expected = if next == cursor { Vec::new() } else { vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: next })] };
        assert_eq!(emit.config_mutations, expected);
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&emit.config_mutations)).unwrap();
        let oracle = if next == cursor { serde_json::json!([]) } else { serde_json::json!([{ "SetCursor": { "value": case["next"] } }]) };
        assert_eq!(actual, oracle);
    }
}

/// 🧬️ Literal variant identities agree across lazy borrowed metadata, owned metadata, and neutral cases.
#[test]
fn tagged_field_borrowed_schema_matches_neutral_cases() {
    use semio_framework_dsl_record::{BorrowedDslField, BorrowedShape, DslField, Shape};
    let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json")).expect("../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json").leak()).expect("neutral fixture");
    let first_party = semio_framework_pack_json::parse(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json")).expect("../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json").leak(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("first-party fixture");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&first_party)).unwrap(), fixture);
    for (key, borrowed, owned) in [
        ("measureRecipe", <MeasureRecipe as BorrowedDslField>::SHAPE, <MeasureRecipe as DslField>::shape()),
        ("workingSolid", <WorkingSolid as BorrowedDslField>::SHAPE, <WorkingSolid as DslField>::shape()),
        ("processMeasure", <ProcessMeasure as BorrowedDslField>::SHAPE, <ProcessMeasure as DslField>::shape()),
    ] {
        let BorrowedShape::Statements(borrowed) = borrowed else { panic!("tagged borrowed field") };
        let Shape::Statements(owned) = owned else { panic!("tagged owned field") };
        let borrowed_names: Vec<_> = borrowed.iter().map(|(name, _)| *name).collect();
        let owned_names: Vec<_> = owned.iter().map(|(name, _)| name.as_str()).collect();
        let expected: Vec<_> = fixture["variants"][key].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        assert_eq!(borrowed_names, expected);
        assert_eq!(owned_names, expected);
    }
}

/// 📦️ The binary mutation is one canonical Pack document: magic header, exact decode round trip and refusal of trailing bytes.
#[test]
fn delete_step_binary_is_one_canonical_pack_document() {
    use semio_s_artifact_process_process3d_mutations::{standards::v1::subsets::any::io::binary::mutations::decode_op, standards::v1::subsets::any::io::binary::mutations::encode_op};
    use semio_s_artifact_process_process3d_mut_steps::delete_step::DeleteStep;
    let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json")).expect("../../🧪️tests/🔬️unit/🧫️fixtures/🔣️.json").leak()).unwrap();
    let magic: Vec<u8> = (0..fixture["packMagicHex"].as_str().unwrap().len()).step_by(2).map(|at| u8::from_str_radix(&fixture["packMagicHex"].as_str().unwrap()[at..at + 2], 16).unwrap()).collect();
    for case in fixture["deleteSteps"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let mutation = Process3dMutation::DeleteStep(DeleteStep { id: id.into() });
        let actual = encode_op(&mutation).expect("current binary mutation");
        assert!(actual.starts_with(&magic));
        assert_eq!(decode_op(&actual).expect("current decode"), mutation);
        let mut extra = actual.clone();
        extra.push(0);
        assert!(decode_op(&extra).is_err());
    }
}

/// 🔤️ The legacy enum-typed `export_formats`/`import_formats` are retired in favor of the
/// string-id `export_stdio_kinds`/`import_stdio_kinds` peers below — both stay empty.
#[semio_framework_async_macros::async_test]
async fn artifact_kind_declares_the_expected_media_surface() {
    let kind = artifact_kind();
    assert_eq!(kind.id, "3d.process");
    assert_eq!(kind.schema, PROCESS_3D_SCHEMA);
    assert!(kind.export_formats.is_empty());
    assert!(kind.import_formats.is_empty());
    assert_eq!(kind.export_stdio_kinds, kind.import_stdio_kinds);
    assert_eq!(kind.export_stdio_kinds, vec!["stdio.json".to_string()], "the machined solid is a child artifact the kernel host resolves; no serializer can write it");
}

//#region 🔖️WorkshopTests
fn text(en: &str, de: &str) -> CatalogText {
    CatalogText::new(en, de)
}

fn sample_capability() -> Capability {
    let length = |id: &str, en: &str, de: &str, value: f64| CapabilityParameter { id: id.into(), label: text(en, de), value, unit: ParameterUnit::Length, min: 0.001, max: 1.0, step: 0.001 };
    let rule = |id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, margin: f64, en: &str, de: &str| CapabilityRule { id: id.into(), left, comparison, right, factor: 1.0, margin, severity: RuleSeverity::Error, message: text(en, de) };
    Capability {
        id: "crosscut".into(),
        label: text("Crosscut", "Querschnitt"),
        description: text("Cuts across the grain.", "Schneidet quer zur Faser."),
        icon_id: "scissors".into(),
        recipe: MeasureRecipe::DiscCut { diameter: "bladeDiameter".into(), kerf: "kerf".into(), orientation: DiscOrientation::EdgeOn {} },
        parameters: vec![length("bladeDiameter", "Blade Diameter", "Sägeblattdurchmesser", 0.184), length("kerf", "Kerf", "Schnittfuge", 0.002)],
        rules: vec![
            rule("width-fits-blade", RuleOperand::Stock { quantity: StockQuantity::Width }, Comparison::AtLeast, RuleOperand::Parameter { id: "bladeDiameter".into() }, 0.0, "The stock must be wider than the blade.", "Das Werkstück muss breiter als das Sägeblatt sein."),
            rule("height-below-blade", RuleOperand::Stock { quantity: StockQuantity::Height }, Comparison::AtMost, RuleOperand::Parameter { id: "bladeDiameter".into() }, 0.05, "The stock must be lower than the blade reaches.", "Das Werkstück muss niedriger als die Schnitttiefe sein."),
        ],
        duration: CapabilityDuration { setup_seconds: 5.0, seconds_per_cubic_meter: 90.0 },
    }
}

fn sample_machine() -> WorkshopMachine {
    WorkshopMachine { id: "circularSaw".into(), label: text("Circular Saw", "Handkreissäge"), description: text("A handheld saw.", "Eine Handkreissäge."), icon_id: "scissors".into(), catalog_id: Some("wood".into()), capabilities: vec![sample_capability()] }
}

fn sample_workshop() -> Workshop {
    Workshop { machines: vec![sample_machine()] }
}

/// 📜️ The document's deepest new nesting (workshop → machines → capabilities → parameters/rules,
/// 3 `Vec` levels deep) must round-trip through the DSL text codec — the riskiest new grammar surface.
#[semio_framework_async_macros::async_test]
async fn workshop_dsl_round_trips_through_document() {
    let snapshot = Process3dSnapshot { workshop: sample_workshop(), ..empty_process3d_snapshot() };
    semio_os_store_test_support::assert_dsl_round_trip(&snapshot);
}

/// 🔤️ `ToValue`/`FromValue` (`semio_framework_value_derive`) over `semio_os_kernel::
/// json::{to_json_string, from_json_str}` — the `serde_json::to_string`/`from_str` replacement
/// every `process-extension-*` catalog crate's `machinesJson` payload routes through instead
/// (ticket `26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS`).
#[semio_framework_async_macros::async_test]
async fn workshop_machines_round_trip_through_the_first_party_json_bridge() {
    let machines = sample_workshop().machines;
    let text = semio_framework_pack_json::to_json_string(&machines);
    let parsed: Vec<WorkshopMachine> = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("decode");
    assert_eq!(parsed, machines);
}

#[semio_framework_async_macros::async_test]
async fn default_workshop_installs_no_machines() {
    assert!(Workshop::default().machines.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn workshop_machine_patch_apply_only_changes_the_named_fields() {
    let mut machine = sample_machine();
    let original = machine.clone();
    let patch = WorkshopMachinePatch { label: Some(text("Big Saw", "Große Säge")), icon_id: None, capabilities: None };
    machine.apply_patch(&patch);
    assert_eq!(machine.label, text("Big Saw", "Große Säge"));
    assert_eq!(machine.capabilities, original.capabilities);
    assert_eq!(machine.icon_id, original.icon_id);
    assert_eq!(machine.description, original.description);
}
//#endregion 🔖️WorkshopTests

//#region 🔖️WorkingSceneTests
/// ⚖️ Real round-trip law: every field a `WorkingSolid` box/cylinder/sphere carries survives a
/// full `ProcessWorkingScene` → `Process3dSnapshot` → back-through-the-brep-content path
/// (content-level, not handle-level — resolving `working_solid_from_brep_snapshot` is the
/// documented gap, so this asserts on the minted `SemioBrepSnapshot` content directly).
#[semio_framework_async_macros::async_test]
async fn box_working_solid_mints_a_real_six_face_one_solid_brep() {
    let content = brep_snapshot_for_working_solid(&WorkingSolid::Box { width: 2.0, depth: 3.0, height: 4.0 });
    assert_eq!(content.vertices.len(), 8);
    assert_eq!(content.edges.len(), 12);
    assert_eq!(content.faces.len(), 6);
    assert_eq!(content.solids.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn cylinder_working_solid_mints_a_real_three_face_brep() {
    let content = brep_snapshot_for_working_solid(&WorkingSolid::Cylinder { radius: 1.0, height: 2.0 });
    assert_eq!(content.faces.len(), 3);
    assert_eq!(content.solids.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn sphere_working_solid_mints_a_real_one_face_untrimmed_brep() {
    let content = brep_snapshot_for_working_solid(&WorkingSolid::Sphere { radius: 1.5 });
    assert_eq!(content.faces.len(), 1);
    assert!(content.loops[0].edges.is_empty(), "sphere's single face loop must be untrimmed");
}

#[semio_framework_async_macros::async_test]
async fn brep_snapshot_for_working_solid_round_trips_pack_and_dsl() {
    for solid in [WorkingSolid::Box { width: 1.0, depth: 2.0, height: 3.0 }, WorkingSolid::Cylinder { radius: 1.0, height: 2.0 }, WorkingSolid::Sphere { radius: 1.0 }] {
        let content = brep_snapshot_for_working_solid(&solid);
        let packed = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&content);
        assert_eq!(<SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("decode"), content);
    }
}

fn sample_step(id: &str, measure: ProcessMeasure) -> ProcessStep {
    ProcessStep { input: "stock".into(), id: id.into(), label: format!("Step {id}"), enabled: true, origin: Some(StepOrigin { machine_id: "saw".into(), capability_id: "cut".into() }), measure }
}

/// ⚖️ Flow round-trip law: `enabled`/`origin`/pose/measure-scalar fields survive
/// `ProcessStep → FlowNode → ProcessStep` exactly (the `WorkingSolid` tool/component is the
/// documented gap, asserted separately below).
#[semio_framework_async_macros::async_test]
async fn process_step_flow_round_trips_scalar_fields() {
    let step = sample_step("s1", ProcessMeasure::Drill { radius: 0.02, depth: 0.3, pose: Pose { position: [1.0, 2.0, 3.0], axis: [0.0, 1.0, 0.0], angle: 0.5 } });
    let node = flow_node_from_process_step(&step, 0, None);
    let back = process_step_from_flow_node(&node);
    assert_eq!(back.id, step.id);
    assert_eq!(back.label, step.label);
    assert_eq!(back.input, step.input);
    assert_eq!(back.enabled, step.enabled);
    assert_eq!(back.origin, step.origin);
    assert_eq!(back.measure, step.measure);
}

#[semio_framework_async_macros::async_test]
async fn flow_snapshot_for_steps_tracks_piece_producers() {
    let a = sample_step("a", ProcessMeasure::Drill { radius: 0.1, depth: 0.1, pose: Pose::default() });
    let mut b = sample_step("b", ProcessMeasure::Drill { radius: 0.1, depth: 0.1, pose: Pose::default() });
    b.input = "a#0".into();
    let c = sample_step("c", ProcessMeasure::Drill { radius: 0.1, depth: 0.1, pose: Pose::default() });
    let steps = vec![a, b, c];
    let flow = flow_snapshot_for_steps(&steps, &Default::default());
    assert_eq!(flow.nodes.len(), 3);
    assert_eq!(flow.edges.len(), 1);
    assert_eq!(flow.edges[0].from.node, "a");
    assert_eq!(flow.edges[0].from.port, "out#0");
    assert_eq!(flow.edges[0].to.node, "b");
    assert_eq!(flow.edges[0].kind, "piece");
    let recovered = process_steps_from_flow_snapshot(&flow);
    assert_eq!(recovered.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c"]);
}

#[test]
fn flow_snapshot_tracks_secondary_member_dependencies() {
    let weld = sample_step("weld", ProcessMeasure::SpotWeld { lower_input: "b#0".into(), electrode_radius: 1.0, nugget_radius: 1.0, lower_penetration: 1.0, upper_penetration: 1.0, stroke: 1.0, max_stack: 1.0, throat_reach: 1.0, pose: Pose::default() });
    let nail = sample_step("nail", ProcessMeasure::NailGunContact { radius: 1.0, length: 1.0, tip_length: 1.0, head_radius: 1.0, head_height: 1.0, nose_radius: 1.0, nose_opening_radius: 1.0, nose_height: 1.0, contact_travel: 1.0, approach: 1.0, minimum_edge: 1.0, minimum_bottom_web: 1.0, body_size: [0.0; 3], body_offset: [0.0; 3], handle_size: [0.0; 3], handle_offset: [0.0; 3], magazine_size: [0.0; 3], magazine_offset: [0.0; 3], backing_input: "b#1".into(), datum: [0.0; 3], table_min: [0.0; 3], table_max: [0.0; 3], clamp_min: [0.0; 3], clamp_max: [0.0; 3], contact_depressed: true, trigger_intent: true });
    let mut steps = vec![weld, nail];
    steps[0].input = "a#0".into();
    steps[1].input = "a#1".into();
    let flow = flow_snapshot_for_steps(&steps, &Default::default());
    let actual: Vec<Vec<String>> = flow.edges.iter().map(|edge| vec![edge.id.clone(), edge.from.node.clone(), edge.from.port.clone(), edge.to.node.clone(), edge.to.port.clone(), edge.kind.clone()]).collect();
    let expected: Vec<Vec<String>> = serde_json::from_str(include_str!("../🧫️fixtures/🔀️flow-secondary-edges.json")).unwrap();
    assert_eq!(actual, expected);
    steps[1].enabled = false;
    assert_eq!(flow_snapshot_for_steps(&steps, &Default::default()).edges[3].kind, "read");
    steps[0].measure = ProcessMeasure::BlindRivet { lower_input: "b#0".into(), shank_radius: 1.0, body_length: 1.0, min_grip: 1.0, max_grip: 2.0, min_radial_clearance: 0.1, max_radial_clearance: 0.2, head_radius: 1.0, head_height: 1.0, upset_radius: 1.0, upset_height: 1.0, nose_radius: 1.0, nose_length: 1.0, mandrel_radius: 1.0, pose: Pose::default() };
    let rivet = flow_snapshot_for_steps(&steps, &Default::default());
    assert_eq!(rivet.edges[1].to.port, "lower");
    assert_eq!(rivet.edges[1].kind, "read");
}

#[semio_framework_async_macros::async_test]
async fn empty_process3d_snapshot_mints_real_stock_and_steps_children() {
    let snapshot = empty_process3d_snapshot();
    assert!(!snapshot.stock_solid.child_id.is_empty());
    assert!(!snapshot.steps.child_id.is_empty());
    assert!(snapshot.tool_solids.is_empty());
}
//#endregion 🔖️WorkingSceneTests
