extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
use semio_s_artifact_process_process3d_harness as context;
use semio_s_artifact_process_process3d_panels::inspection::*;
use semio_s_artifact_process_process3d_kit::{editor::process3d::terminology::process3d_measure_label, editor::process3d::terminology::Process3dLabels};
use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::Pose, snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::Stock, snapshot::WorkingSolid, snapshot::WorkshopMachine};
use semio_plugin::tree_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_s_artifact_process_process3d_commands::step::add_step;
use semio_s_artifact_process_process3d_editor::Process3dCommand;
use semio_s_artifact_process_process3d_kit::PROCESS3D_INTERACTION_DOMAIN;
use semio_framework::DslValue;

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_inspection_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert_eq!(definition.body_key.as_deref(), Some(PROCESS_3D_PLAY_BODY_INSPECTION));
}

//#region 🔖️AddStepDispatch
/// 🌉️ An addressed `AddStep` dispatches a real `CreateStep` mutation against `step_payloads`.
#[semio_framework_async_macros::async_test]
async fn add_step_dispatches_its_mutation() {
    let mut app = context::app();
    let (_, receipt) = context::settled_dispatch(&mut app, context::add_fitting_step(None));
    assert!(context::published_a_document_mutation(&receipt), "AddStep must dispatch its CreateStep mutation");
}

/// 🪚️ The catalogue-routed (machine/capability-addressed) `AddStep` checks the capability rules against the
/// stock: the installed circular saw cuts at most 65 mm deep and the timber beam is taller, so
/// `add_step::handle` refuses with `process3d.capability.stock-limit` and the document keeps its steps.
#[semio_framework_async_macros::async_test]
async fn add_step_via_catalogue_refuses_a_stock_beyond_the_capability_rules() {
    use semio_plugin::artifact_app_laws::{dispatch_original_fixture_command, fixture_identity, meta, settle_registered_typed_operation};
    let mut app = context::app();
    context::install_catalog_machine(&mut app, "wood", "circularSaw");
    let before = app.snapshot().expect("document").step_payloads.len();
    let command = Process3dCommand::AddStep(add_step::AddStep { machine_id: "circularSaw".into(), capability_id: "crosscut".into(), position: Some([0.0, 0.0, 0.15]) });
    let meta = meta("local");
    let outcome = match ::semio_framework_async::poll::resolve_ready(dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx())) {
        Err(fault) => format!("{fault:?}"),
        Ok(result) => format!("{result:?} {:?}", ::semio_framework_async::poll::resolve_ready(settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx())).err()),
    };
    assert!(outcome.contains("process3d.capability.stock-limit"), "expected stock-limit refusal: {outcome}");
    assert_eq!(app.snapshot().expect("document").step_payloads.len(), before);
}

#[semio_framework_async_macros::async_test]
async fn installed_capability_dispatches() {
    let mut app = context::app();
    let (_, receipt) = context::settled_dispatch(&mut app, context::add_fitting_step(None));
    assert!(context::published_a_document_mutation(&receipt), "an installed capability must reach the document lane");
}
/// 🧭️ Machine-addressed requests never fall back to a generic operation.
#[semio_framework_async_macros::async_test]
async fn add_step_rejects_incomplete_and_mismatched_machine_addresses() {
    use semio_plugin::artifact_app_laws::{dispatch_original_fixture_command, fixture_identity, meta, settle_registered_typed_operation};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../machine-address.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut app = context::app();
        let before = app.snapshot().expect("document").step_payloads.len();
        let command = Process3dCommand::AddStep(add_step::AddStep {
            machine_id: case["machineId"].as_str().unwrap_or_default().into(),
            capability_id: case["capabilityId"].as_str().unwrap_or_default().into(),
            position: None,
        });
        let meta = meta("local");
        let outcome = match ::semio_framework_async::poll::resolve_ready(dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx())) {
            Err(fault) => format!("{fault:?}"),
            Ok(result) => format!("{result:?} {:?}", ::semio_framework_async::poll::resolve_ready(settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx())).err()),
        };
        assert!(outcome.contains("process3d.capability.missing"), "address {case}: {outcome}");
        assert_eq!(app.snapshot().expect("document").step_payloads.len(), before, "address {case}");
    }
}

//#endregion 🔖️AddStepDispatch

//#region 🔖️SelectionInspector
fn add_drill_step(app: &mut context::Process3dApp) {
    let (_, receipt) = context::settled_dispatch(app, Process3dCommand::AddStep(add_step::AddStep { machine_id: "drill".into(), capability_id: "drill".into(), position: Some([0.0, 0.0, 0.15]) }));
    assert!(context::published_a_document_mutation(&receipt), "the installed geometry drill must add a step");
}

fn select(app: &mut context::Process3dApp, id: &str) {
    select_at(app, id, "object");
}

fn select_at(app: &mut context::Process3dApp, id: &str, granularity: &str) {
    let targets = serde_json::to_string(&vec![protocol::InteractionTarget { granularity: granularity.into(), id: id.into() }]).expect("targets serialize");
    let args = DslValue::Object(vec![
        ("domainId".to_string(), DslValue::String(PROCESS3D_INTERACTION_DOMAIN.into())),
        ("targets".to_string(), DslValue::String(targets)),
        ("merge".to_string(), DslValue::String("replace".into())),
        ("method".to_string(), DslValue::String("pick".into())),
    ]);
    context::action(app, semio_plugin::INTERACTION_SELECT_ACTION_ID, Some(&args));
}

#[semio_framework_async_macros::async_test]
async fn empty_selection_still_renders_the_empty_state() {
    let mut app = context::app_with_registry();
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_INSPECTION);
    assert!(rendered.contains("process3d-play-inspector.empty"));
}

#[semio_framework_async_macros::async_test]
async fn canonical_stock_faces_render_the_stock_fields() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../stock-face.json")).unwrap();
    let mut app = context::app_with_registry();
    assert_eq!(app.snapshot().expect("snapshot").stock_id, "beam");
    for case in cases.as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        select_at(&mut app, id, if id == "beam" { "object" } else { "face" });
        let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_INSPECTION);
        let expected = case["stock"].as_bool().unwrap();
        assert_eq!(rendered.contains("process3d-play-inspector.stock.solid.width.input"), expected, "selection {id}: {rendered}");
        if expected {
            assert!(rendered.contains("process3d-play-inspector.stock.id"), "selection {id}: {rendered}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn selected_stock_id_renders_its_dimensions() {
    let mut app = context::app_with_registry();
    let snapshot = app.snapshot().expect("snapshot");
    let stock_id = snapshot.stock_id.clone();
    let stock = snapshot.stock_payload.clone();
    let semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::Box { width, height, .. } = &stock.solid else { panic!("the seeded example's stock is a box: {:?}", stock.solid) };
    select(&mut app, &stock_id);
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_INSPECTION);
    assert!(rendered.contains("process3d-play-inspector.stock"), "expected the stock section: {rendered}");
    assert!(rendered.contains("process3d-play-inspector.stock.solid.width.input"), "expected the seeded stock's width {width}: {rendered}");
    assert!(rendered.contains("process3d-play-inspector.stock.solid.height.input"), "expected the seeded stock's height {height}: {rendered}");
}

#[semio_framework_async_macros::async_test]
async fn selected_step_id_renders_its_label_and_measure_kind() {
    let mut app = context::app_with_registry();
    add_drill_step(&mut app);
    let step = app.snapshot().expect("snapshot").step_payloads.last().expect("added step").clone();
    select(&mut app, &step.id);
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_INSPECTION);
    assert!(rendered.contains("process3d-play-inspector.step"), "expected the step section: {rendered}");
    assert!(rendered.contains(&step.label), "expected the step's label {}: {rendered}", step.label);
    assert!(rendered.contains("Kind: Drill"), "expected the measure kind: {rendered}");
    assert!(rendered.contains("process3d-play-inspector.step.radius.input"), "expected an editable drill radius: {rendered}");
}

/// 🪟️ A capability section authors itself CLOSED, so it states its parameter count and materialises
/// nothing until the reader opens it — the machine summary above it is open and carries its fields.
#[semio_framework_async_macros::async_test]
async fn selected_machine_id_renders_its_capabilities() {
    let mut app = context::app_with_registry();
    select(&mut app, "machine:cncRouter");
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_INSPECTION);
    assert!(rendered.contains("process3d-play-inspector.machine"), "expected the machine section: {rendered}");
    assert!(rendered.contains("CNC Router"), "expected the machine's label: {rendered}");
    assert!(rendered.contains("process3d-play-inspector.capability.pocket"), "expected the router's pocket capability section: {rendered}");
    assert!(!rendered.contains("Kerf: 0.05"), "a closed capability section materialises no parameter rows: {rendered}");
}

/// ⚖️ LAW (b)/(c): a capability section states its parameter count while closed and materialises
/// exactly those rows once the host opens its window. Driven through `render` with an explicit
/// selection rather than the live `interactionSelect` path, so the law pins the PANEL's windowing and
/// not the framework's selection admission (which its four neighbours above already exercise).
#[semio_framework_async_macros::async_test]
async fn a_capability_section_stamps_its_total_closed_and_materialises_it_open() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_plugin::{TreeWindowRequest, TreeWindows, ViewModel};
    let fixture = saw_fixture(0.05);
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let section = "process3d-play-inspector.capability.cut";
    let project = |windows: &TreeWindows<'_>| {
        let node = render(&fixture, &["machine:saw".to_string()], None, labels, windows).expect("inspector renders");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("inspector projection")
    };

    let closed = project(&TreeWindows::unhosted());
    assert!(closed.contains("Generic Saw"), "the open machine summary carries its fields: {closed}");
    assert!(closed.contains(section), "the capability section is a row even while closed: {closed}");
    assert!(!closed.contains("Kerf: 0.05"), "a closed capability section materialises no parameter rows: {closed}");
    let projection: serde_json::Value = serde_json::from_str(&closed).expect("inspector projection json");
    let total = find_window_total(&projection, section).unwrap_or_else(|| panic!("{section} stamps no window: {closed}"));
    assert_eq!(total, 6, "a closed capability section still states its two parameters plus the verdict, tool and duration rows and its one rule row: {closed}");

    let view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: PROCESS_3D_PLAY_BODY_INSPECTION.into(), node_key: section.into(), open: Some(true), offset: 0, rows: 32 }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let opened = project(&TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_INSPECTION));
    assert!(opened.contains("process3d-play-inspector.capability.cut.kerf.input"), "opening the section materialises its parameters: {opened}");
    assert!(opened.contains("process3d-play-inspector.capability.cut.bladeDiameter.input"), "…all of them: {opened}");
    assert!(!opened.contains(".more\""), "a windowed inspector has no continuation row: {opened}");
}

/// 🔎️ The `window.total` one container stamped, found by key anywhere in a projected body.
fn find_window_total(node: &serde_json::Value, key: &str) -> Option<u64> {
    if node["key"].as_str() == Some(key) {
        return node["component"]["window"]["total"].as_u64();
    }
    node["children"].as_array().and_then(|children| children.iter().find_map(|child| find_window_total(child, key)))
}

//#endregion 🔖️SelectionInspector

fn pane_node<'a>(root: &'a serde_json::Value, key: &str) -> &'a serde_json::Value {
    fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
        if node["key"].as_str() == Some(key) {
            return Some(node);
        }
        node["children"].as_array()?.iter().find_map(|child| find(child, key))
    }
    find(root, key).unwrap_or_else(|| panic!("missing {key}"))
}

fn commit_pane_field(app: &mut context::Process3dApp, input: &serde_json::Value, id: &str, field: &str, value: serde_json::Value) {
    let binding = &input["bindings"][0];
    assert_eq!(binding["trigger"], "commit");
    assert_eq!(binding["action"]["scope"], "s.process.process3d@1/*#editor");
    assert_eq!(binding["args"]["target"], id);
    assert_eq!(binding["args"]["field"], field);
    let mut args = binding["args"].clone();
    args["value"] = value;
    let args: DslValue = semio_framework_pack_json::from_json_str(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let receipt = context::settled_action(app, binding["action"]["name"].as_str().unwrap(), Some(&args)).1;
    assert!(context::published_a_document_mutation(&receipt));
}

#[semio_framework_async_macros::async_test]
async fn selected_step_inspector_dispatches_its_number_binding() {
    let mut app = context::app_with_registry();
    add_drill_step(&mut app);
    let snapshot = app.snapshot().expect("current process");
    let index = snapshot.step_payloads.len() - 1;
    let id = snapshot.step_payloads[index].id.clone();
    select(&mut app, &id);
    let inspector = |app: &mut context::Process3dApp| serde_json::from_str::<serde_json::Value>(&context::render(app, PROCESS_3D_PLAY_BODY_INSPECTION)).unwrap();
    let projection = inspector(&mut app);
    let label = "process3d-play-inspector.step.label.input";
    commit_pane_field(&mut app, pane_node(&projection, label), &id, "label", serde_json::json!("Renamed cut"));
    let projection = inspector(&mut app);
    assert_eq!(pane_node(&projection, label)["component"]["value"], "Renamed cut");
    let key = "process3d-play-inspector.step.radius.input";
    let input = pane_node(&projection, key);
    assert_eq!(input["component"]["kind"], "number");
    assert_eq!(input["accessibility"]["label"], "Radius");
    commit_pane_field(&mut app, input, &id, "radius", serde_json::json!(0.04));
    let updated = inspector(&mut app);
    assert_eq!(pane_node(&updated, key)["component"]["value"], "0.04");
    let move_earlier = &pane_node(&updated, "process3d-play-inspector.step.move-earlier")["component"]["target"];
    assert_eq!(move_earlier["scope"], "s.process.process3d@1/*#editor");
    assert_eq!(move_earlier["activation"], "moveStep");
    assert_eq!(move_earlier["args"]["index"].as_f64(), Some((index - 1) as f64));
}

#[semio_framework_async_macros::async_test]
async fn stock_and_workshop_inspector_dispatch_their_own_fields() {
    let mut app = context::app_with_registry();
    let snapshot = app.snapshot().expect("current process");
    let id = snapshot.stock_id.clone();
    select(&mut app, &id);
    let stock = |app: &mut context::Process3dApp| serde_json::from_str::<serde_json::Value>(&context::render(app, PROCESS_3D_PLAY_BODY_INSPECTION)).unwrap();
    let projection = stock(&mut app);
    let width = "process3d-play-inspector.stock.solid.width.input";
    let position = "process3d-play-inspector.stock.pose.x.input";
    let label = "process3d-play-inspector.stock.label.input";
    commit_pane_field(&mut app, pane_node(&projection, width), &id, "width", serde_json::json!("1.25"));
    commit_pane_field(&mut app, pane_node(&projection, position), &id, "posX", serde_json::json!(0.5));
    commit_pane_field(&mut app, pane_node(&projection, label), &id, "label", serde_json::json!("123"));
    let updated = stock(&mut app);
    assert_eq!(pane_node(&updated, width)["component"]["value"], "1.25");
    assert_eq!(pane_node(&updated, position)["component"]["value"], "0.5");
    assert_eq!(pane_node(&updated, label)["component"]["value"], "123");

    context::install_catalog_machine(&mut app, "wood", "circularSaw");
    let machine_id = "machine:circularSaw";
    let section = "process3d-play-inspector.capability.crosscut";
    select(&mut app, machine_id);
    let view = semio_plugin::ViewModel {
        tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: PROCESS_3D_PLAY_BODY_INSPECTION.into(), node_key: section.into(), open: Some(true), offset: 0, rows: 32 }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let workshop = |app: &mut context::Process3dApp| serde_json::from_str::<serde_json::Value>(&context::render_with_view(app, PROCESS_3D_PLAY_BODY_INSPECTION, &view)).unwrap();
    let projection = workshop(&mut app);
    let label = "process3d-play-inspector.machine.label.input";
    let parameter = "process3d-play-inspector.capability.crosscut.kerf.input";
    commit_pane_field(&mut app, pane_node(&projection, label), machine_id, "label", serde_json::json!("Workshop saw"));
    commit_pane_field(&mut app, pane_node(&projection, parameter), machine_id, "crosscut.kerf", serde_json::json!(0.004));
    let updated = workshop(&mut app);
    assert_eq!(pane_node(&updated, label)["component"]["value"], "Workshop saw");
    assert_eq!(pane_node(&updated, parameter)["component"]["value"], "0.004");
}

//#region 🔖️RichInspection
use semio_s_artifact_process_process3d_model::snapshot::{CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, MeasureRecipe, ParameterUnit, RuleOperand, RuleSeverity, StepOrigin, StockQuantity, Workshop};
use semio_plugin::{TreeWindowRequest, ViewModel};

/// 🪚️ A saw whose cut capability has bounded length parameters, a hard stock-height rule and a soft placement-free hint.
fn saw_fixture(kerf: f64) -> Process3dSnapshot {
    let length = |id: &str, en: &str, de: &str, value: f64, min: f64, max: f64, step: f64| CapabilityParameter { id: id.into(), label: CatalogText::new(en, de), value, unit: ParameterUnit::Length, min, max, step };
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop {
        machines: vec![WorkshopMachine {
            id: "saw".into(),
            label: CatalogText::new("Generic Saw", "Generische Säge"),
            description: CatalogText::new("A saw.", "Eine Säge."),
            icon_id: "scissors".into(),
            catalog_id: None,
            capabilities: vec![Capability {
                id: "cut".into(),
                label: CatalogText::new("Cut", "Schneiden"),
                description: CatalogText::new("Cuts.", "Schneidet."),
                icon_id: "scissors".into(),
                recipe: MeasureRecipe::DiscCut { diameter: "bladeDiameter".into(), kerf: "kerf".into(), orientation: Default::default() },
                parameters: vec![length("bladeDiameter", "Blade Diameter", "Sägeblattdurchmesser", 0.4, 0.05, 1.0, 0.01), length("kerf", "Kerf", "Schnittfuge", kerf, 0.001, 0.1, 0.001)],
                rules: vec![CapabilityRule {
                    id: "reach".into(),
                    left: RuleOperand::Parameter { id: "bladeDiameter".into() },
                    comparison: Comparison::AtLeast,
                    right: RuleOperand::Stock { quantity: StockQuantity::Height },
                    factor: 1.0,
                    margin: 0.0,
                    severity: RuleSeverity::Error,
                    message: CatalogText::new("Blade reaches the stock", "Blatt erreicht das Rohteil"),
                }],
                duration: CapabilityDuration { setup_seconds: 30.0, seconds_per_cubic_meter: 100.0 },
            }],
        }],
    };
    fixture
}

fn project_with(fixture: &Process3dSnapshot, selected: &str, locale: semio_ui_locale::Locale, open: bool) -> serde_json::Value {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: PROCESS_3D_PLAY_BODY_INSPECTION.into(), node_key: "process3d-play-inspector.capability.cut".into(), open: Some(open), offset: 0, rows: 64 }],
        ..ViewModel::new(locale, semio_ui_locale::Terminology::Native)
    };
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&view);
    let node = render(fixture, &[selected.to_string()], None, labels, &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_INSPECTION)).expect("inspector renders");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("inspector projection");
    serde_json::from_str(&json).expect("inspector projection json")
}

/// 📏️ Parameter fields carry unit, range and step from the capability parameter, show the unit in the label and a range hint.
#[test]
fn capability_parameters_render_as_bounded_unit_aware_numbers() {
    let projection = project_with(&saw_fixture(0.005), "machine:saw", semio_ui_locale::Locale::En, true);
    let kerf = pane_node(&projection, "process3d-play-inspector.capability.cut.kerf.input");
    assert_eq!(kerf["component"]["min"], 0.001);
    assert_eq!(kerf["component"]["max"], 0.1);
    assert_eq!(kerf["component"]["step"], 0.001);
    assert_eq!(kerf["component"]["displayFactor"], 1000.0);
    let row = pane_node(&projection, "process3d-play-inspector.capability.cut.kerf");
    assert!(row["component"]["label"].to_string().contains("Kerf (mm)"), "{row}");
    assert!(row["component"]["description"].to_string().contains("1mm … 100mm (Step size 1mm)"), "{row}");
}

/// 🌐️ The same section in German: catalog texts, labels and units are localized.
#[test]
fn capability_parameters_and_verdict_render_in_german() {
    let text = project_with(&saw_fixture(0.005), "machine:saw", semio_ui_locale::Locale::De, true).to_string();
    for expected in ["Generische Säge", "Schneiden", "Schnittfuge (mm)", "Sägeblattdurchmesser (mm)", "Bereich: 1mm … 100mm (Schrittweite 1mm)", "Dauer: ≈ ", "Werkzeug"] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    assert!(!text.contains("Kerf"), "{text}");
}

/// 🚨️ Live range diagnostics: an out-of-range parameter shows an error line stating the bound against the actual value; an in-range one shows none.
#[test]
fn out_of_range_parameters_show_a_live_range_diagnostic() {
    let fine = project_with(&saw_fixture(0.005), "machine:saw", semio_ui_locale::Locale::En, true).to_string();
    assert!(!fine.contains("out of range"), "{fine}");
    let broken = project_with(&saw_fixture(0.5), "machine:saw", semio_ui_locale::Locale::En, true).to_string();
    assert!(broken.contains("✕ Error: Kerf is out of range (needs ≤ 100mm, have 500mm)"), "{broken}");
    let german = project_with(&saw_fixture(0.5), "machine:saw", semio_ui_locale::Locale::De, true).to_string();
    assert!(german.contains("Schnittfuge liegt außerhalb des Bereichs (benötigt ≤ 100mm, vorhanden 500mm)"), "{german}");
}

/// 🚨️ The shared range diagnostic fixture (`../range-diagnostic.json`, validated by `../range-diagnostic-oracle.cjs` and readable by the browser scenario): every case shows the declared English and German diagnostic, or none, and the diagnostic is live, so correcting the value removes it.
#[test]
fn range_diagnostics_match_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../range-diagnostic.json")).expect("range diagnostic fixture");
    assert_eq!(fixture["parameter"]["id"], "kerf");
    assert_eq!(fixture["parameter"]["min"].as_f64(), Some(0.001));
    assert_eq!(fixture["parameter"]["max"].as_f64(), Some(0.1));
    for case in fixture["cases"].as_array().expect("cases") {
        let value = case["value"].as_f64().expect("value");
        for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            let shown = project_with(&saw_fixture(value), "machine:saw", locale, true).to_string();
            let marker = if key == "en" { "out of range" } else { "außerhalb des Bereichs" };
            match case["diagnostic"].as_object() {
                None => assert!(!shown.contains(marker), "{} ({key}): no diagnostic expected: {shown}", case["name"]),
                Some(diagnostic) => {
                    let line = fixture["texts"][key].as_str().expect("template").replace("{label}", fixture["parameter"]["label"][key].as_str().expect("label")).replace("{operator}", diagnostic["operator"].as_str().expect("operator")).replace("{bound}", diagnostic["bound"].as_str().expect("bound")).replace("{value}", diagnostic["value"].as_str().expect("value"));
                    assert!(shown.contains(&line), "{} ({key}): missing {line}: {shown}", case["name"]);
                }
            }
        }
    }
}

/// 🎞️ A selected step shows its origin capability by localized label, the rule verdict at the step's own placement and the duration of its own measure.
#[test]
fn a_selected_step_shows_its_origin_outcomes_and_duration() {
    let mut fixture = saw_fixture(0.005);
    fixture.stock_payload.solid = WorkingSolid::Box { width: 0.5, depth: 0.5, height: 0.6 };
    let measure = ProcessMeasure::Cut { tool: WorkingSolid::Cylinder { radius: 0.2, height: 0.005 }, pose: Pose::default() };
    fixture.step_payloads = vec![ProcessStep { id: "step-1".into(), label: "Cut".into(), input: "stock".into(), enabled: true, origin: Some(StepOrigin { machine_id: "saw".into(), capability_id: "cut".into() }), measure }];
    let english = project_with(&fixture, "step-1", semio_ui_locale::Locale::En, false).to_string();
    for expected in ["Generic Saw", "✕ Error: Blade reaches the stock (needs ≥ 600mm, have 400mm)", "Tool", "Ø 400 × 5 mm", "Duration", "≈ 30 s"] {
        assert!(english.contains(expected), "missing {expected}: {english}");
    }
    let german = project_with(&fixture, "step-1", semio_ui_locale::Locale::De, false).to_string();
    assert!(german.contains("✕ Fehler: Blatt erreicht das Rohteil (benötigt ≥ 600mm, vorhanden 400mm)") && german.contains("Dauer") && german.contains("Generische Säge"), "{german}");
    fixture.stock_payload.solid = WorkingSolid::Box { width: 0.5, depth: 0.5, height: 0.2 };
    let fine = project_with(&fixture, "step-1", semio_ui_locale::Locale::En, false).to_string();
    assert!(fine.contains("OK") && !fine.contains("✕ Error"), "{fine}");
}
//#endregion 🔖️RichInspection
