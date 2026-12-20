extern crate semio_os_kernel as store;
use semio_s_artifact_process_process3d_harness as context;
use semio_s_artifact_process_process3d_panels::catalogue::*;
use semio_s_artifact_process_process3d_kit::iconed_tree_item_with_action;
use semio_s_artifact_process_process3d_kit::installed_catalogs;
use semio_s_artifact_process_process3d_kit::process3d_action;
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::MachineCatalog, snapshot::Process3dSnapshot, snapshot::WorkingSolid, snapshot::WorkshopMachine};
use semio_plugin::tree_item_desc;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

/// 🪵️ Both wood machines' capabilities render as tree items (labels present) whether the current
/// stock satisfies their rules or not — `stock_validation_context` now checks real dimensions, so
/// this only asserts presence; the pass/fail split itself is covered by
/// `catalogue_flags_a_violated_max_rule_and_not_a_satisfied_one` below with a fixture this test
/// doesn't have to depend on the shared example document's own stock for.
#[semio_framework_async_macros::async_test]
async fn catalogue_lists_workshop_wood_machines() {
    let mut app = context::app();
    context::install_catalog_machine(&mut app, "wood", "circularSaw");
    context::install_catalog_machine(&mut app, "wood", "tableSaw");
    let rendered = context::render_open(&mut app, PROCESS_3D_PLAY_BODY_CATALOGUE, &["process3d-play-catalogue.wood"]);
    assert!(rendered.contains("Circular Saw"), "expected wood's circular saw in the catalogue: {rendered}");
    assert!(rendered.contains("Table Saw"), "expected wood's table saw in the catalogue: {rendered}");
}

/// 🪚️ Equivalent analytic and imported solids admit the same capability rows.
#[semio_framework_async_macros::async_test]
async fn catalogue_flags_a_violated_max_rule_and_not_a_satisfied_one() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_process_process3d_model::snapshot::{brep_snapshot_for_working_solid, pack_imported_brep, Stock, Workshop};
    let law: serde_json::Value = serde_json::from_str(include_str!("stock-capabilities.json")).unwrap();
    let [width, depth, height] = std::array::from_fn(|axis| law["stockSizeMetres"][axis].as_f64().unwrap());
    let box_solid = WorkingSolid::Box { width, depth, height };
    let imported_solid = pack_imported_brep(&brep_snapshot_for_working_solid(&box_solid)).unwrap();
    let capabilities = law["capabilities"].as_array().unwrap();
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop {
        machines: vec![machine(capabilities.iter().map(|row| {
            let mut capability = capability(row["id"].as_str().unwrap(), vec![rule("reach", RuleOperand::Stock { quantity: StockQuantity::Height }, RuleOperand::Parameter { id: "maxCutDepth".into() }, 1.0, Comparison::AtMost, RuleSeverity::Error)]);
            capability.label = CatalogText::new(row["label"].as_str().unwrap(), row["label"].as_str().unwrap());
            capability.parameters.push(length("maxCutDepth", row["maxDepthMetres"].as_f64().unwrap(), 0.01, 1.0, 0.01));
            capability
        }).collect())],
    };
    for solid in [box_solid, imported_solid] {
        fixture.stock_payload = Stock { material: None, id: "stock".into(), label: "Stock".into(), solid, pose: Default::default() };
        let rendered = project(&fixture, &TreeWindows::unhosted());
        let projection: serde_json::Value = serde_json::from_str(&rendered).unwrap();
        let rows = projection["children"][0]["children"].as_array().unwrap();
        for (expected, row) in capabilities.iter().zip(rows) {
            assert_eq!(row["key"].as_str().unwrap(), format!("process3d-catalogue.saw.{}", expected["id"].as_str().unwrap()));
            let available = expected["available"].as_bool().unwrap();
            let component = &row["component"];
            assert_eq!(component["target"]["activation"].as_str() == Some("addStep"), available, "{row}");
            assert_eq!(row["disabled"].as_bool().unwrap_or(false), !available, "an unavailable row is disabled but still listed: {row}");
            let placement = component["rowActions"].as_array().and_then(|actions| actions.iter().find(|action| action["verb"] == "placeCapability"));
            assert_eq!(placement.is_some(), available, "{row}");
            if available {
                assert_eq!(component["target"]["args"], serde_json::json!({ "machineId": "saw", "capabilityId": expected["id"] }));
            }
        }
        assert_eq!(rows.len(), capabilities.len());
        assert!(rendered.contains("needs ≤ 100mm, have 200mm"), "{rendered}");
    }
}

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_catalogue_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_CATALOGUE_ID);
    assert_eq!(definition.body_key.as_deref(), Some(PROCESS_3D_PLAY_BODY_CATALOGUE));
}

//#region 🔖️Fixtures
use semio_s_artifact_process_process3d_model::snapshot::{CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, MeasureRecipe, ParameterUnit, PlacementQuantity, RuleOperand, RuleSeverity, StockQuantity, Workshop};

fn length(id: &str, value: f64, min: f64, max: f64, step: f64) -> CapabilityParameter {
    CapabilityParameter { id: id.into(), label: CatalogText::new(id, id), value, unit: ParameterUnit::Length, min, max, step }
}

fn rule(id: &str, left: RuleOperand, right: RuleOperand, factor: f64, comparison: Comparison, severity: RuleSeverity) -> CapabilityRule {
    CapabilityRule { id: id.into(), left, comparison, right, factor, margin: 0.0, severity, message: CatalogText::new(format!("Rule {id} holds"), format!("Regel {id} gilt")) }
}

/// 🪚️ A 3 x 300 x 50 mm blade cut with the given rules.
fn capability(id: &str, rules: Vec<CapabilityRule>) -> Capability {
    Capability {
        id: id.into(),
        label: CatalogText::new(format!("Cut {id}"), format!("Schnitt {id}")),
        description: CatalogText::new("Cuts a slot.", "Schneidet einen Schlitz."),
        icon_id: "scissors".into(),
        recipe: MeasureRecipe::BladeCut { kerf: "kerf".into(), length: "length".into(), depth: "depth".into() },
        parameters: vec![length("kerf", 0.003, 0.001, 0.01, 0.001), length("length", 0.3, 0.05, 1.0, 0.01), length("depth", 0.05, 0.01, 0.2, 0.005)],
        rules,
        duration: CapabilityDuration { setup_seconds: 30.0, seconds_per_cubic_meter: 1000.0 },
    }
}

fn machine(capabilities: Vec<Capability>) -> WorkshopMachine {
    WorkshopMachine { id: "saw".into(), label: CatalogText::new("Saw", "Säge"), description: CatalogText::new("A saw.", "Eine Säge."), icon_id: "scissors".into(), catalog_id: None, capabilities }
}

/// 🪵️ A 500 x 500 x 200 mm stock offering an ok, a warning (soft reach), an error (hard reach) and a placement-pending (edge distance) capability.
fn states_fixture() -> semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot {
    let reach = |id: &str, factor: f64, severity| rule(id, RuleOperand::Stock { quantity: StockQuantity::Height }, RuleOperand::Parameter { id: "depth".into() }, factor, Comparison::AtLeast, severity);
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.stock_payload.solid = WorkingSolid::Box { width: 0.5, depth: 0.5, height: 0.2 };
    fixture.workshop = Workshop {
        machines: vec![machine(vec![
            capability("ok", vec![reach("reach", 1.0, RuleSeverity::Error)]),
            capability("warn", vec![reach("soft-reach", 10.0, RuleSeverity::Warning)]),
            capability("err", vec![reach("hard-reach", 10.0, RuleSeverity::Error)]),
            capability("edge", vec![rule("edge", RuleOperand::Placement { quantity: PlacementQuantity::EdgeDistance }, RuleOperand::Constant { value: 0.02 }, 1.0, Comparison::AtLeast, RuleSeverity::Error)]),
        ])],
    };
    fixture
}

fn project_in(fixture: &semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot, locale: semio_ui_locale::Locale) -> serde_json::Value {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&ViewModel::new(locale, semio_ui_locale::Terminology::Native));
    let node = render(fixture, "[]", labels, &TreeWindows::unhosted()).expect("catalogue renders");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("catalogue projection");
    serde_json::from_str(&json).expect("catalogue projection json")
}

fn row<'a>(projection: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
    fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
        if node["key"].as_str() == Some(key) {
            return Some(node);
        }
        node["children"].as_array()?.iter().find_map(|child| find(child, key))
    }
    find(projection, &format!("process3d-catalogue.saw.{id}")).unwrap_or_else(|| panic!("missing row {id}: {projection}"))
}

fn rule_texts(row: &serde_json::Value) -> Vec<String> {
    row["children"].as_array().cloned().unwrap_or_default().iter().map(|child| child["component"]["label"].to_string()).collect()
}
//#endregion 🔖️Fixtures

//#region 🔖️RowStates
/// 🔨️ A Nail Gun catalogue row opens fixture-aware placement with its capability identity.
#[test]
fn nail_gun_catalogue_routes_to_certified_placement() {
    let law: serde_json::Value = serde_json::from_str(include_str!("stock-capabilities.json")).unwrap();
    let expected = &law["nailGun"];
    let capability_id = expected["capabilityId"].as_str().unwrap();
    let binding = || "length".to_owned();
    let vector = || std::array::from_fn(|_| binding());
    let mut nail = capability(capability_id, Vec::new());
    nail.recipe = MeasureRecipe::NailGunContact {
        radius: binding(), length: binding(), tip_length: binding(), head_radius: binding(),
        head_height: binding(), nose_radius: binding(), nose_opening_radius: binding(),
        nose_height: binding(), contact_travel: binding(), approach: binding(),
        minimum_edge: binding(), minimum_bottom_web: binding(), body_size: vector(),
        body_offset: vector(), handle_size: vector(), handle_offset: vector(),
        magazine_size: vector(), magazine_offset: vector(),
    };
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop { machines: vec![machine(vec![nail])] };
    let projection = project_in(&fixture, semio_ui_locale::Locale::En);
    let rendered = row(&projection, capability_id);
    assert_eq!(rendered["component"]["target"]["activation"], expected["activation"]);
    assert_eq!(rendered["component"]["target"]["args"], serde_json::json!({"machineId":"saw","capabilityId":capability_id}));
    assert!(rendered["component"]["description"].as_str().unwrap().contains(expected["guidance"].as_str().unwrap()));
}


/// 🧱️ A Rotary Hammer row selects guarded placement and asks for fixture evidence.
#[test]
fn rotary_hammer_catalogue_routes_to_guarded_placement() {
    let law: serde_json::Value = serde_json::from_str(include_str!("stock-capabilities.json")).unwrap();
    let expected = &law["rotaryHammer"];
    let capability_id = expected["capabilityId"].as_str().unwrap();
    let binding = || "length".to_owned();
    let vector = || std::array::from_fn(|_| binding());
    let mut rotary = capability(capability_id, Vec::new());
    rotary.recipe = MeasureRecipe::RotaryHammerAnchorBore {
        radius: binding(), depth: binding(), tip_length: binding(), max_drill_depth: binding(), usable_bit_length: binding(), stop_depth: binding(), approach: binding(), minimum_web: binding(), minimum_edge: binding(), collar_radius: binding(), collar_height: binding(), guard_radius: binding(), guard_height: binding(), body_size: vector(), body_offset: vector(),
    };
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop { machines: vec![machine(vec![rotary])] };
    let projection = project_in(&fixture, semio_ui_locale::Locale::En);
    let rendered = row(&projection, capability_id);
    assert_eq!(rendered["component"]["target"]["activation"], expected["activation"]);
    assert_eq!(rendered["component"]["target"]["args"], serde_json::json!({"machineId":"saw","capabilityId":capability_id}));
    assert!(rendered["component"]["description"].as_str().unwrap().contains(expected["guidance"].as_str().unwrap()));
}

/// ✅️ An ok row is actionable and unmarked: add + placement actions, a passed checklist line, tool size and duration in its description.
#[test]
fn an_ok_row_is_actionable_and_lists_its_passed_rule() {
    let projection = project_in(&states_fixture(), semio_ui_locale::Locale::En);
    let ok = row(&projection, "ok");
    assert_eq!(ok["component"]["target"]["activation"], "addStep");
    assert!(ok["component"]["rowActions"].as_array().unwrap().iter().any(|action| action["verb"] == "placeCapability"), "{ok}");
    assert!(ok["disabled"].as_bool() != Some(true), "{ok}");
    assert_eq!(ok["component"]["label"], "Saw — Cut ok");
    let description = ok["component"]["description"].as_str().unwrap();
    assert!(description.contains("Cuts a slot.") && description.contains("Tool: 3 × 300 × 50 mm") && description.contains("Duration ≈ 30 s"), "{description}");
    assert_eq!(rule_texts(ok), vec![r#""✓ OK: Rule reach holds (needs ≥ 50mm, have 200mm)""#.to_string()]);
}

/// ⚠️ A warning row stays actionable and carries a visible warning marker, its reason and the failed line.
#[test]
fn a_warning_row_stays_actionable_with_a_warning_marker() {
    let projection = project_in(&states_fixture(), semio_ui_locale::Locale::En);
    let warn = row(&projection, "warn");
    assert_eq!(warn["component"]["target"]["activation"], "addStep", "{warn}");
    assert!(warn["disabled"].as_bool() != Some(true), "{warn}");
    assert!(warn["component"]["label"].as_str().unwrap().starts_with("⚠ "), "{warn}");
    assert!(warn["component"]["description"].as_str().unwrap().starts_with("Rule soft-reach holds (needs ≥ 500mm, have 200mm)"), "{warn}");
    assert_eq!(rule_texts(warn), vec![r#""⚠ Warning: Rule soft-reach holds (needs ≥ 500mm, have 200mm)""#.to_string()]);
}

/// ⛔️ An error row loses its action and is disabled, yet stays listed with the reason and failed line.
#[test]
fn an_error_row_is_disabled_but_explains_why() {
    let projection = project_in(&states_fixture(), semio_ui_locale::Locale::En);
    let err = row(&projection, "err");
    assert_eq!(err["disabled"], true, "{err}");
    assert!(err["component"]["target"].is_null() && err["component"]["rowActions"].as_array().map(Vec::is_empty).unwrap_or(true), "{err}");
    assert!(err["component"]["label"].as_str().unwrap().starts_with("✕ "), "{err}");
    assert!(err["component"]["description"].as_str().unwrap().starts_with("Rule hard-reach holds (needs ≥ 500mm, have 200mm)"), "{err}");
    assert_eq!(rule_texts(err), vec![r#""✕ Error: Rule hard-reach holds (needs ≥ 500mm, have 200mm)""#.to_string()]);
    assert!(err["accessibility"]["description"].as_str().map_or(true, |text| text.starts_with("Placement blocked")), "{err}");
}

/// 📍️ A placement-dependent rule reads "checked at placement" and does not disable the row.
#[test]
fn a_placement_dependent_rule_is_checked_at_placement() {
    let projection = project_in(&states_fixture(), semio_ui_locale::Locale::En);
    let edge = row(&projection, "edge");
    assert_eq!(edge["component"]["target"]["activation"], "addStep", "{edge}");
    assert_eq!(rule_texts(edge), vec![r#""… Checked at placement: Rule edge holds""#.to_string()]);
}

/// 🌐️ The same rows in German: catalog texts, status words, units and the checklist are localized.
#[test]
fn rows_render_localized_in_german() {
    let projection = project_in(&states_fixture(), semio_ui_locale::Locale::De);
    assert_eq!(row(&projection, "ok")["component"]["label"], "Säge — Schnitt ok");
    let description = row(&projection, "ok")["component"]["description"].as_str().unwrap();
    assert!(description.contains("Schneidet einen Schlitz.") && description.contains("Werkzeug: 3 × 300 × 50 mm") && description.contains("Dauer ≈ 30 s"), "{description}");
    assert_eq!(rule_texts(row(&projection, "err")), vec![r#""✕ Fehler: Regel hard-reach gilt (benötigt ≥ 500mm, vorhanden 200mm)""#.to_string()]);
    assert_eq!(rule_texts(row(&projection, "warn")), vec![r#""⚠ Warnung: Regel soft-reach gilt (benötigt ≥ 500mm, vorhanden 200mm)""#.to_string()]);
    assert_eq!(rule_texts(row(&projection, "edge")), vec![r#""… Wird beim Platzieren geprüft: Regel edge gilt""#.to_string()]);
}

/// 🪫️ A stock with no extent disables every row with the load-a-solid hint, in both languages.
#[test]
fn a_stock_without_extent_disables_rows_with_a_hint() {
    let mut fixture = states_fixture();
    fixture.stock_payload.solid = WorkingSolid::ImportedMesh { mesh_url: String::new() };
    let english = project_in(&fixture, semio_ui_locale::Locale::En);
    assert_eq!(row(&english, "ok")["disabled"], true);
    assert!(row(&english, "ok")["component"]["description"].as_str().unwrap().starts_with("Load a closed solid with valid dimensions."));
    assert!(row(&project_in(&fixture, semio_ui_locale::Locale::De), "ok")["component"]["description"].as_str().unwrap().starts_with("Geschlossenen Körper"));
}
//#endregion 🔖️RowStates

//#region 🪟️WindowLaws
use semio_plugin::{TreeWindowRequest, TreeWindows, ViewModel};

/// 🔎️ `(total, offset, row keys)` of one container, read off a projected body.
fn container_of(json: &str, key: &str) -> (u64, u64, Vec<String>) {
    fn walk(node: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
        if node["key"].as_str() == Some(key) {
            return Some(node.clone());
        }
        node["children"].as_array().and_then(|children| children.iter().find_map(|child| walk(child, key)))
    }
    let projection: serde_json::Value = serde_json::from_str(json).expect("catalogue projection json");
    let node = walk(&projection, key).unwrap_or_else(|| panic!("{key} is not in the rendered catalogue: {json}"));
    let window = node["component"]["window"].as_object().unwrap_or_else(|| panic!("{key} stamps no window: {json}"));
    (
        window.get("total").and_then(serde_json::Value::as_u64).unwrap_or_default(),
        window.get("offset").and_then(serde_json::Value::as_u64).unwrap_or_default(),
        node["children"].as_array().cloned().unwrap_or_default().iter().map(|row| row["key"].as_str().unwrap_or_default().to_string()).collect(),
    )
}

/// 🌾️ A workshop an order of magnitude past any viewport: one uncataloged machine carrying 80
/// capabilities, every one of them satisfiable (no rules), so the section's window is what bounds
/// the tree and nothing else.
fn oversized_workshop() -> semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot {
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop { machines: vec![machine((0..80).map(|index| capability(&format!("cut-{index:03}"), Vec::new())).collect())] };
    fixture
}

/// 🚚️ Reads through the retiring PROJECTION, never `serde_json::to_string` on a `BuiltNode`.
fn project(fixture: &semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot, windows: &TreeWindows<'_>) -> String {
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let node = render(fixture, "[]", labels, windows).expect("catalogue renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("catalogue projection")
}

fn window_view(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> ViewModel {
    ViewModel { tree_windows: vec![TreeWindowRequest { body_key: PROCESS_3D_PLAY_BODY_CATALOGUE.into(), node_key: node_key.into(), open, offset, rows }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// ⚖️ LAW (a): the capability section stamps its whole extent, materialises at most its slice, and
/// never summarises the remainder as a `+n` / `…more` continuation row.
#[test]
fn an_oversized_catalogue_stamps_its_full_capability_count() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&oversized_workshop(), &TreeWindows::unhosted());
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_CATALOGUE_WORKSHOP);
    assert_eq!(total, 80, "the workshop section stamps every capability: {json}");
    assert_eq!(offset, 0, "a first paint starts at zero");
    assert!(rows.len() <= 80, "the section materialises at most its slice: {json}");
    assert!(!json.contains(".more\""), "a windowed catalogue has no continuation row: {json}");
    assert!(!json.contains(r#""label":"+"#), "a windowed catalogue publishes no `+n` label: {json}");
}

/// ⚖️ LAW (b): a closed section states its extent and materialises nothing — the quick-swap stock
/// section authors itself CLOSED, so it is already the closed case on a first paint.
#[test]
fn a_closed_catalogue_section_stamps_its_total_with_no_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&oversized_workshop(), &TreeWindows::unhosted());
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_CATALOGUE_STOCK);
    assert_eq!(total, 9, "the author-closed stock section still states its nine kinds: {json}");
    assert_eq!(offset, 0);
    assert!(rows.is_empty(), "an author-closed section materialises nothing: {json}");

    let view = window_view(PROCESS_3D_PLAY_CATALOGUE_WORKSHOP, Some(false), 0, 0);
    let closed = project(&oversized_workshop(), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_CATALOGUE));
    let (total, _, rows) = container_of(&closed, PROCESS_3D_PLAY_CATALOGUE_WORKSHOP);
    assert_eq!(total, 80, "a host-closed section still states its extent: {closed}");
    assert!(rows.is_empty(), "a host-closed section materialises nothing: {closed}");
}

/// ⚖️ LAW (c): a host window request materialises exactly `[offset, offset + rows)`, keyed by the
/// row's own `{machine}.{capability}` id.
#[test]
fn a_catalogue_window_request_materialises_exactly_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_CATALOGUE_WORKSHOP, Some(true), 40, 6);
    let json = project(&oversized_workshop(), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_CATALOGUE));
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_CATALOGUE_WORKSHOP);
    assert_eq!(total, 80);
    assert_eq!(offset, 40, "the stamped offset is the requested one: {json}");
    let expected: Vec<String> = (40..46).map(|index| format!("process3d-catalogue.saw.cut-{index:03}")).collect();
    assert_eq!(rows, expected, "exactly entries [40, 46) are materialised: {json}");
}

/// ⚖️ LAW (d), as it applies to the catalogue: its rows are install/add ACTIONS, not domain pick
/// targets, so the tree declares no `interactionDomain` and every materialised row keeps its own
/// `addStep` activation (the domain-pick form of law (d) is pinned on `📌️panels/🗿️artifact`).
#[test]
fn catalogue_rows_are_action_rows_not_domain_pick_targets() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_CATALOGUE_WORKSHOP, Some(true), 0, 4);
    let json = project(&oversized_workshop(), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_CATALOGUE));
    let projection: serde_json::Value = serde_json::from_str(&json).expect("catalogue projection json");
    assert!(projection["component"]["interactionDomain"].as_str().is_none(), "the catalogue declares no interaction domain: {json}");
    assert!(projection["bindings"].as_array().map(|bindings| bindings.is_empty()).unwrap_or(true), "the catalogue carries no tree-level interactionSelect: {json}");
    for section in projection["children"].as_array().cloned().unwrap_or_default() {
        if section["key"].as_str() != Some(PROCESS_3D_PLAY_CATALOGUE_WORKSHOP) {
            continue;
        }
        let rows = section["children"].as_array().cloned().unwrap_or_default();
        assert_eq!(rows.len(), 4, "the requested four rows: {json}");
        for row in rows {
            assert!(row["component"]["granularity"].as_str().is_none(), "an action row declares no pick granularity: {row}");
            assert_eq!(row["component"]["target"]["activation"].as_str(), Some("addStep"), "an action row keeps its own addStep activation: {row}");
        }
    }
}
//#endregion 🪟️WindowLaws
