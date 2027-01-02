use super::*;
use crate::model::Model;

fn snapshot_of(model: &Model) -> EnergyModelSnapshot {
    EnergyModelSnapshot::from_model(model).expect("admissible fixture model")
}

/// 🧫️ ANSI/ASHRAE 140 case 600 — zone 1, surfaces 40..45, windows 50/51, materials 10..21, glazing
/// 22, gas gap 23, constructions 30..33, thermostat 62.
fn demo() -> EnergyModelSnapshot {
    snapshot_of(&crate::examples::demo::model())
}

fn selecting(ids: &[&str]) -> EnergyModelInteractionSnapshot {
    EnergyModelInteractionSnapshot { selected_ids: ids.iter().map(|id| (*id).to_string()).collect(), ..Default::default() }
}

fn panel(snapshot: &EnergyModelSnapshot, ids: &[&str], locale: Locale) -> String {
    panel_with(snapshot, ids, &EnergyModelConfig::default(), locale)
}

fn panel_with(snapshot: &EnergyModelSnapshot, ids: &[&str], config: &EnergyModelConfig, locale: Locale) -> String {
    let built = render(snapshot, &selecting(ids), config, None, locale, &TreeWindows::unhosted()).expect("energy inspector assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(built)).expect("energy inspector projection")
}

fn english(ids: &[&str]) -> String {
    panel(&demo(), ids, Locale::En)
}

/// 🔎️ The projected node carrying `key`, anywhere under the body.
fn node_at<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| node_at(child, key))
}

fn component_at(json: &str, key: &str) -> String {
    let tree: serde_json::Value = serde_json::from_str(json).expect("the inspector projection is JSON");
    let node = node_at(&tree, key).unwrap_or_else(|| panic!("no node keyed {key} in {json}"));
    node["component"]["type"].as_str().expect("every projected component names its type").to_owned()
}

/// 🌲️ Every inspector body is a `Component::Tree` of sections and `treeItem` rows.
fn carries_a_tree(json: &str) -> bool {
    json.contains("\"tree\"") || json.contains("\"treeSection\"") || json.contains("\"treeItem\"")
}

#[semio_framework_async_macros::async_test]
async fn mechanical_ventilation_design_preview_names_its_basis_and_values() {
    let mut model = crate::examples::bestest_650::model();
    model.mechanical_ventilations[0].fan_delta_pressure_pa = 300.0;
    model.mechanical_ventilations[0].fan_total_efficiency = 0.6;
    let snapshot = snapshot_of(&model);
    for (locale, title, ach, fan) in [
        (Locale::En, "At full schedule · design estimate", "Design air changes", "Design fan power"),
        (Locale::De, "Bei vollem Zeitplan · Auslegungswert", "Auslegungs-Luftwechsel", "Ventilatorleistung bei Auslegung"),
    ] {
        let json = panel(&snapshot, &["64"], locale);
        for expected in [title, ach, fan, "13.141666667", "236.55", "1/h", "W"] {
            assert!(json.contains(expected), "{expected}: {json}");
        }
    }
    let (ach, fan) = entities::ventilation_estimates(0.4731, None, 300.0, 0.6);
    assert!(ach.is_none());
    assert!((fan.unwrap() - 236.55).abs() < 1e-9);
    assert!(entities::ventilation_estimates(0.4731, Some(0.0), 300.0, 0.0).0.is_none());
    assert!(entities::ventilation_estimates(0.4731, Some(0.0), 300.0, 0.0).1.is_none());
}

#[semio_framework_async_macros::async_test]
async fn mechanical_ventilation_explains_invalid_fan_efficiency() {
    let mut model = crate::examples::bestest_650::model();
    for (efficiency, invalid) in [(0.0, true), (1.01, true), (0.6, false), (1.0, false)] {
        model.mechanical_ventilations[0].fan_total_efficiency = efficiency;
        let snapshot = snapshot_of(&model);
        for (locale, explanation) in [
            (Locale::En, "Fan efficiency must be greater than 0% and at most 100%"),
            (Locale::De, "Der Ventilatorwirkungsgrad muss größer als 0 % und höchstens 100 % sein"),
        ] {
            let json = panel(&snapshot, &["64"], locale);
            assert_eq!(json.contains(explanation), invalid, "{efficiency}: {json}");
            assert_eq!(json.contains("ventilation.efficiency-invalid"), invalid, "{efficiency}: {json}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn central_air_inspector_shows_design_in_both_languages() {
    use crate::model::{AirCoolingCoilDesign, AirEconomizerDesign, AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign, EntityId, HeatSourceKind, ModelAirLoop};
    let mut model = crate::examples::demo::model();
    model.air_loops.push(ModelAirLoop { id: EntityId(900), name: "Loop".into(), supply_node_id: 1, return_node_id: 2, design_supply_air_flow_m3_s: 0.5, terminal_zone_ids: vec![EntityId(1)] });
    model.air_system_designs.push(AirSystemDesign { id: EntityId(901), air_loop_id: EntityId(900), availability_schedule_id: crate::schedule::ScheduleId(1), setpoint_manager_id: EntityId(902), minimum_supply_temperature_c: 13.0, maximum_supply_temperature_c: 35.0, fan_pressure_pa: 600.0, fan_efficiency: 0.6, heating: Some(AirHeatingCoilDesign { source: HeatSourceKind::NaturalGas, efficiency: 0.9, capacity_w: 20000.0 }), cooling: Some(AirCoolingCoilDesign { capacity_w: 15000.0, cop: 3.2, sensible_heat_ratio: 0.75 }), economizer: Some(AirEconomizerDesign::FixedDryBulb { lockout_c: 19.0 }), heat_recovery_effectiveness: Some(0.7), terminals: vec![AirTerminalDesign { zone_id: EntityId(1), supply_flow_m3_s: 0.5, reheat: None }] });
    let snapshot = snapshot_of(&model);
    for (locale, title, source) in [(Locale::En, "Central air design", "Natural gas"), (Locale::De, "Zentrales Lüftungssystem", "Erdgas")] {
        let json = panel(&snapshot, &["900"], locale);
        assert!(json.contains(title), "{json}");
        assert!(json.contains(source), "{json}");
        assert!(json.contains("energy-model-inspection.air-design.terminal.1"), "{json}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_panel_tab_declares_the_framework_inspection_slot_and_this_body_key() {
    let tab = definition();
    assert_eq!(tab.body_key.as_deref(), Some(BODY_KEY));
    assert_eq!(tab.group, PanelGroup::Details);
}

/// 🟫️ A selected surface offers every editable field of the record plus its derived geometry.
#[semio_framework_async_macros::async_test]
async fn a_selected_surface_renders_its_whole_editable_record() {
    let json = english(&["40"]);
    assert_eq!(component_at(&json, "energy-model-inspection.surface.name.input"), "input", "{json}");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.class.select"), "select");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.boundary.select"), "select");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.construction.select"), "select");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.sun-exposed.toggle"), "toggle");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.wind-exposed.toggle"), "toggle");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.multiplier.input"), "input");
    assert_eq!(component_at(&json, "energy-model-inspection.surface.area"), "treeItem", "a derived quantity is reported, never offered as a control");
    assert!(json.contains(SET_SURFACE_PROPERTY_ACTION_ID), "every control dispatches the surface property verb");
    assert!(json.contains("exteriorWall"), "the class select offers this editor's own class vocabulary");
    assert!(carries_a_tree(&json), "{json}");
}

/// 🪟️ A selected window offers all fifteen scalars plus its glazing construction — the fields the
/// `diff_fenestrations` step this ticket added makes reachable at all.
#[semio_framework_async_macros::async_test]
async fn a_selected_window_renders_every_fenestration_field() {
    let json = english(&["50"]);
    for row in ["name", "u-value", "area", "height", "sill-height", "frame", "divider", "overhang-depth", "overhang-offset", "fin-depth", "fin-offset"] {
        assert!(json.contains(&format!("energy-model-inspection.fenestration.{row}.input")), "{row} missing from {json}");
    }
    assert_eq!(component_at(&json, "energy-model-inspection.fenestration.shgc.slider"), "slider");
    assert_eq!(component_at(&json, "energy-model-inspection.fenestration.vlt.slider"), "slider");
    assert_eq!(component_at(&json, "energy-model-inspection.fenestration.glazing.select"), "select");
    assert!(json.contains(SET_FENESTRATION_PROPERTY_ACTION_ID));
    assert!(json.contains("\"uValueWM2K\""), "the binding names the field it patches");
    assert!(carries_a_tree(&json), "{json}");
}

/// 🧾️ Editable fields are `treeItem` rows whose inline control stays bound to its command.
#[semio_framework_async_macros::async_test]
async fn a_window_u_value_row_is_a_bound_number_input_inside_a_tree_row() {
    let json = english(&["50"]);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("the inspector projection is JSON");
    let control = node_at(&tree, "energy-model-inspection.fenestration.u-value.input").unwrap_or_else(|| panic!("{json}"));
    assert_eq!(control["component"]["type"].as_str(), Some("input"), "{control}");
    assert_eq!(control["component"]["kind"].as_str(), Some("number"), "{control}");
    let bindings = control["bindings"].to_string();
    assert!(bindings.contains(SET_FENESTRATION_PROPERTY_ACTION_ID), "{bindings}");
    assert!(bindings.contains("uValueWM2K"), "the binding names the field it patches: {bindings}");
    assert!(bindings.contains("\"50\""), "the binding addresses the selected window: {bindings}");
    assert!(!bindings.contains("\"value\""), "the control's own value is merged by the host, never authored here: {bindings}");
    let row = node_at(&tree, "energy-model-inspection.fenestration.u-value").unwrap_or_else(|| panic!("{json}"));
    assert_eq!(row["component"]["type"].as_str(), Some("treeItem"), "the input sits inside its labelled tree row: {row}");
    assert_eq!(control["accessibility"]["label"], row["component"]["label"]);
}

#[semio_framework_async_macros::async_test]
async fn a_selected_zone_renders_its_five_fields_and_a_delete_verb() {
    let json = english(&["1"]);
    assert_eq!(component_at(&json, "energy-model-inspection.zone.name.input"), "input", "{json}");
    assert_eq!(component_at(&json, "energy-model-inspection.zone.volume.input"), "input");
    assert_eq!(component_at(&json, "energy-model-inspection.zone.multiplier.input"), "input");
    assert_eq!(component_at(&json, "energy-model-inspection.zone.conditioned.toggle"), "toggle");
    assert_eq!(component_at(&json, "energy-model-inspection.zone.floor-area.toggle"), "toggle");
    assert!(json.contains(SET_ZONE_PROPERTY_ACTION_ID));
    assert_eq!(component_at(&json, "energy-model-inspection.actions.delete"), "treeItem", "a zone can be deleted from the inspector");
    assert!(json.contains(crate::editor_commands::DELETE_ZONE_ACTION_ID));
}

#[semio_framework_async_macros::async_test]
async fn a_selected_material_mixes_inputs_and_bounded_sliders() {
    let json = english(&["10"]);
    assert_eq!(component_at(&json, "energy-model-inspection.material.conductivity.input"), "input", "{json}");
    assert_eq!(component_at(&json, "energy-model-inspection.material.thermal-absorptance.slider"), "slider");
    assert_eq!(component_at(&json, "energy-model-inspection.material.solar-absorptance.slider"), "slider");
    assert_eq!(component_at(&json, "energy-model-inspection.material.visible-absorptance.slider"), "slider");
    assert!(json.contains(SET_MATERIAL_PROPERTY_ACTION_ID));
    assert_eq!(component_at(&json, "energy-model-inspection.material.name.input"), "input", "`set-material-property` carries text now, so a material can be renamed");
    assert_eq!(component_at(&json, "energy-model-inspection.material.roughness.select"), "select", "`change-material-roughness` landed, so roughness is a real control");
    assert!(json.contains("mediumRough"), "the roughness select offers this editor's own vocabulary: {json}");
}

/// 🧊️ Lane A's `change-glazing-material-*`/`change-gas-material-*` kinds landed, so both catalogues
/// are editable — except the four reflectances and the infrared transmittance, which still have no
/// mutation kind and are therefore reported rather than offered as a control that would refuse.
#[semio_framework_async_macros::async_test]
async fn glazing_and_gas_materials_expose_exactly_the_fields_a_mutation_kind_names() {
    let glazing = english(&["22"]);
    assert_eq!(component_at(&glazing, "energy-model-inspection.glazing.thickness.input"), "input", "{glazing}");
    assert_eq!(component_at(&glazing, "energy-model-inspection.glazing.solar-transmittance.slider"), "slider");
    assert_eq!(component_at(&glazing, "energy-model-inspection.glazing.emissivity-front.slider"), "slider");
    assert!(glazing.contains(SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID));
    assert_eq!(component_at(&glazing, "energy-model-inspection.glazing.solar-reflectance"), "treeItem", "a field with no mutation kind is reported, never offered");
    assert!(carries_a_tree(&glazing), "{glazing}");
    let gas = english(&["23"]);
    assert_eq!(component_at(&gas, "energy-model-inspection.gas.kind.select"), "select", "{gas}");
    assert_eq!(component_at(&gas, "energy-model-inspection.gas.thickness.input"), "input");
    assert!(gas.contains(SET_GAS_MATERIAL_PROPERTY_ACTION_ID));
    assert!(gas.contains("argon"), "the gas select offers this editor's own fill-gas vocabulary");
}

/// 🧱️ The construction form: an EDITABLE layer stack (a select per layer, a remove button per layer,
/// one appending select) plus the U-value that stack implies, read straight from the engine's own
/// `material::construction_u_value`.
#[semio_framework_async_macros::async_test]
async fn a_selected_construction_edits_its_layer_stack_and_reports_its_u_value() {
    let json = english(&["30"]);
    assert_eq!(component_at(&json, "energy-model-inspection.construction.name.input"), "input", "{json}");
    assert_eq!(component_at(&json, "energy-model-inspection.construction.layer.0.select"), "select", "a layer is re-pointed, not just reported: {json}");
    assert_eq!(component_at(&json, "energy-model-inspection.construction.layer.0.remove.button"), "treeItem");
    assert_eq!(component_at(&json, "energy-model-inspection.construction.add-layer.select"), "select");
    assert!(json.contains(SET_CONSTRUCTION_PROPERTY_ACTION_ID), "every layer control dispatches the construction verb");
    assert!(json.contains("replaceLayer:0"), "the layer select names the slot it replaces: {json}");
    assert!(json.contains("removeLayer"), "the remove button carries its own index: {json}");
    assert!(json.contains("Wood Siding") || json.contains("Plasterboard"), "a layer reads as its material's name: {json}");
    assert!(carries_a_tree(&json), "{json}");

    let model = crate::examples::demo::model();
    let construction = model.constructions.iter().find(|entry| entry.id.0 == 30).expect("construction 30");
    let layers: Vec<crate::model::Material> = construction.layer_material_ids.iter().filter_map(|layer| model.materials.iter().find(|material| material.id == *layer).cloned()).collect();
    if layers.len() == construction.layer_material_ids.len() && !layers.is_empty() {
        let expected = crate::material::construction_u_value(&layers, crate::material::R_FILM_INTERIOR_M2K_W, crate::material::R_FILM_EXTERIOR_M2K_W);
        assert!(json.contains(&format!("{expected:.3}")), "the U-value row prints the engine's own number ({expected:.3}): {json}");
    }
}

/// 🌡️ THE law the shape-only predecessor got backwards: it asserted the edited key was ABSENT,
/// certifying exactly the shape that made every setpoint edit write the bridge's default. What
/// matters is not the shape but the ROUND TRIP — build the row, merge `value` the way the react host
/// does, run it through `command_from_action`, and check the decoded command carries the typed
/// number.
#[semio_framework_async_macros::async_test]
async fn a_thermostat_control_round_trips_the_typed_number_through_the_action_bridge() {
    let json = english(&["62"]);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let control = node_at(&tree, "energy-model-inspection.thermostat.heating-throttle.input").unwrap_or_else(|| panic!("{json}"));
    let bindings = control["bindings"].to_string();
    assert!(bindings.contains(SET_THERMOSTAT_SETPOINTS_ACTION_ID), "{bindings}");
    assert!(bindings.contains("heatingThrottleRangeK"), "the whole record travels, the edited key included: {bindings}");
    assert!(bindings.contains("\"field\""), "and `field` names the slot the host-merged value belongs in: {bindings}");
    assert_eq!(component_at(&json, "energy-model-inspection.thermostat.heating-schedule.select"), "select");

    let command = bridged(control, "4.5");
    let model = crate::examples::demo::model();
    let thermostat = model.thermostats.iter().find(|entry| entry.id.0 == 62).expect("thermostat 62");
    assert_eq!(
        command,
        crate::editor_commands::EnergyModelEditorCommand::SetThermostatSetpoints {
            thermostat: 62,
            zone: thermostat.zone_id.0,
            heating_schedule: thermostat.heating_setpoint_schedule_id.0,
            cooling_schedule: thermostat.cooling_setpoint_schedule_id.0,
            heating_throttle_range_k: 4.5,
            cooling_throttle_range_k: thermostat.cooling_throttle_range_k,
        },
        "the control's own binding, merged as the host merges it, decodes to the typed number"
    );
}

/// 📍️ Same round trip for a site control: it names its own field and nothing else.
#[semio_framework_async_macros::async_test]
async fn a_site_control_round_trips_the_typed_number_through_the_action_bridge() {
    let mut model = crate::examples::demo::model();
    model.site.north_axis_deg = 15.0;
    let json = panel(&snapshot_of(&model), &[], Locale::En);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let control = node_at(&tree, "energy-model-inspection.site.north-axis.input").unwrap_or_else(|| panic!("{json}"));
    let command = bridged(control, "30");
    assert_eq!(
        command,
        crate::editor_commands::EnergyModelEditorCommand::SetSite { latitude_deg: None, longitude_deg: None, elevation_m: None, time_zone_hours: None, north_axis_deg: Some(30.0) },
        "the north-axis control writes 30.0 into its own field only, not the bridge's 0.0 default: {json}"
    );
}

/// 🌉️ Runs ONE projected control through the exact wire path a click takes: its authored args, the
/// host's `{value}` merge (`🗣️Interpreter/🟦️.tsx` `dispatchDeclarativeControlAction`), then
/// `command_from_action`. Nothing here is a shape assertion — the point is what the bridge DECODES.
fn bridged_result(control: &serde_json::Value, value: &str) -> Result<crate::editor_commands::EnergyModelEditorCommand, semio_plugin::Fault> {
    let binding = control["bindings"].as_array().and_then(|bindings| bindings.first()).unwrap_or_else(|| panic!("the control carries a binding: {control}"));
    let action = binding["action"]["name"].as_str().unwrap_or_else(|| panic!("the binding names its action: {binding}")).to_string();
    let scalar = |value: &serde_json::Value| match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    let mut entries: Vec<(String, semio_plugin::DslValue)> = match &binding["args"] {
        serde_json::Value::Object(map) => map.iter().map(|(key, value)| (key.clone(), semio_plugin::DslValue::String(scalar(value)))).collect(),
        serde_json::Value::Array(pairs) => pairs
            .iter()
            .filter_map(|pair| {
                let entry = pair.as_array()?;
                Some((entry.first()?.as_str()?.to_string(), semio_plugin::DslValue::String(scalar(entry.get(1)?))))
            })
            .collect(),
        _ => Vec::new(),
    };
    entries.retain(|(key, _)| key != "value");
    entries.push(("value".to_string(), semio_plugin::DslValue::String(value.to_string())));
    crate::editor_commands::args_bridge::command_from_action(&action, Some(&semio_plugin::DslValue::Object(entries)))
}

fn bridged(control: &serde_json::Value, value: &str) -> crate::editor_commands::EnergyModelEditorCommand {
    bridged_result(control, value).unwrap_or_else(|fault| panic!("{fault:?}"))
}

/// 📍️ Nothing selected: the document summary plus the SITE, which is a singleton with no
/// `EntityId` and therefore has nowhere else to be edited from.
#[semio_framework_async_macros::async_test]
async fn nothing_selected_renders_the_document_summary_and_the_editable_site() {
    let law: serde_json::Value = serde_json::from_str(include_str!("📋️control-names.json")).unwrap();
    let snapshot = demo();
    for (tag, locale) in [("en", Locale::En), ("de", Locale::De)] {
        let json = panel(&snapshot, &[], locale);
        assert!(json.contains("energy-model-inspection.summary.zones"), "{json}");
        assert!(json.contains(SET_SITE_ACTION_ID));
        assert!(!json.contains(SET_SURFACE_PROPERTY_ACTION_ID));
        assert!(carries_a_tree(&json), "{json}");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        for row in law["controls"].as_array().unwrap() {
            let parent = format!("{ROOT}.{}", row["row"].as_str().unwrap());
            let kind = row["suffix"].as_str().unwrap();
            let key = format!("{parent}.{kind}");
            let parent = node_at(&tree, &parent).expect("inspector control row");
            let control = node_at(parent, &key).expect("inspector control");
            assert_eq!(control["component"]["type"], kind, "{key}");
            assert_eq!(control["accessibility"]["label"], row[tag], "{key} in {tag}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_id_no_collection_owns_falls_back_to_the_summary() {
    let json = english(&["99999"]);
    assert!(json.contains("energy-model-inspection.summary.zones"), "{json}");
    let unparsable = english(&["not-a-number"]);
    assert!(unparsable.contains("energy-model-inspection.summary.zones"), "{unparsable}");
}

#[semio_framework_async_macros::async_test]
async fn a_multi_selection_headers_the_count_and_inspects_the_first() {
    let json = english(&["40", "41", "50"]);
    assert!(json.contains("Only surface items change"), "{json}");
    for id in ["40", "41", "50"] {
        assert!(json.contains(&format!("\"{id}\"")));
    }
    assert!(json.contains("energy-model-inspection.surface.name.input"), "the form belongs to the first resolvable id");
}

#[semio_framework_async_macros::async_test]
async fn german_resolves_every_field_label_the_inspector_binds() {
    let snapshot = demo();
    assert!(panel(&snapshot, &["40"], Locale::De).contains("Randbedingung"));
    assert!(panel(&snapshot, &["50"], Locale::De).contains("Brüstungshöhe (m)"));
    assert!(panel(&snapshot, &["1"], Locale::De).contains("Konditioniert"));
    assert!(panel(&snapshot, &[], Locale::De).contains("Standort"));
}

//#region 🎨️ResultsSection
/// 🎨️ Lane D's `set-result-field` had no rendered control anywhere. It has one now, in a Results
/// section the inspector shows with NOTHING selected and under EVERY entity form — so the colour
/// field is one click away whatever the reader is looking at.
#[semio_framework_async_macros::async_test]
async fn every_body_carries_the_result_field_selector() {
    for ids in [&[][..], &["40"][..], &["50"][..], &["1"][..], &["10"][..], &["22"][..], &["23"][..], &["30"][..], &["62"][..]] {
        let json = english(ids);
        assert_eq!(component_at(&json, "energy-model-inspection.results.field.select"), "select", "selection {ids:?} lost the result-field control: {json}");
        assert!(json.contains(crate::editor_edit::windows::simulation::SET_RESULT_FIELD_ACTION_ID), "selection {ids:?}: the control dispatches the colour verb");
        for field in crate::editor_config::ResultField::ALL {
            assert!(json.contains(field.id()), "selection {ids:?}: the select offers {}", field.id());
        }
        assert!(carries_a_tree(&json), "{json}");
    }
}

/// 🎨️ The select reads back the CONFIG's current field, and authors no `field` argument — the bridge
/// prefers a named `field` over the host-merged `value`, so authoring one would pin every pick to the
/// value already held and make the control inert.
#[semio_framework_async_macros::async_test]
async fn the_result_field_select_reads_the_config_and_leaves_value_to_the_host() {
    use crate::editor_config::ResultField;
    let mut config = EnergyModelConfig::default();
    config.result_field = ResultField::SolarAbsorbed.id().into();
    let json = panel_with(&demo(), &[], &config, Locale::En);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let control = node_at(&tree, "energy-model-inspection.results.field.select").unwrap_or_else(|| panic!("{json}"));
    assert_eq!(control["component"]["value"].as_str(), Some(ResultField::SolarAbsorbed.id()), "the select shows the field the config holds: {control}");
    let bindings = control["bindings"].to_string();
    assert!(!bindings.contains("\"field\""), "no `field` is authored, or the host's merged value would be ignored: {bindings}");

    let command = bridged(control, ResultField::ConductionGain.id());
    assert_eq!(command, crate::editor_commands::EnergyModelEditorCommand::SetResultField { field: ResultField::ConductionGain.id().into() });
    assert!(panel_with(&demo(), &[], &config, Locale::De).contains("Solare Absorption"), "and the labels are authored in both languages");
}

/// 🚧️ The review's second finding: `interzone` needs a partner, so the boundary select no longer
/// offers it and a partner picker does the job instead — round-tripped through the bridge, not
/// asserted as a shape.
#[semio_framework_async_macros::async_test]
async fn a_surface_form_picks_its_interzone_partner_and_never_offers_a_partnerless_interzone() {
    let json = english(&["40"]);
    let tree: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let boundary = node_at(&tree, "energy-model-inspection.surface.boundary.select").unwrap_or_else(|| panic!("{json}"));
    assert!(!boundary.to_string().contains("interzone"), "a kind that always refuses without a partner is not offered: {boundary}");
    assert!(boundary.to_string().contains("outdoorAir"), "the kinds a lone select CAN apply are still offered: {boundary}");

    let partner = node_at(&tree, "energy-model-inspection.surface.partner.select").unwrap_or_else(|| panic!("no partner picker in {json}"));
    let command = bridged(partner, "41");
    assert_eq!(
        command,
        crate::editor_commands::EnergyModelEditorCommand::SetSurfaceProperty { surface: 40, property: "interzonePartner".into(), value: "41".into(), partner_surface: 0 },
        "picking a neighbour is what makes a surface interzone"
    );
}
//#endregion 🎨️ResultsSection

/// ⌨️ LAW (input commit-mode lint, audit F-4): no inspector field publishes one document edit per keystroke — names
/// commit on blur or Enter, numbers and sliders are continuous presses (the framework scrub), for every entity kind.
#[semio_framework_async_macros::async_test]
async fn no_inspector_field_edits_the_document_per_keystroke() {
    for ids in [&["40"][..], &["50"], &["1"], &["10"], &["22"], &["23"], &["30"], &["62"], &[]] {
        let tree: serde_json::Value = serde_json::from_str(&english(ids)).expect("the inspector projection is JSON");
        assert_eq!(semio_plugin::artifact_app_laws::document_input_commit_findings(&tree, &|_| true), Vec::<String>::new(), "{ids:?}");
    }
}

/// 📍️ Surface and window vertices expose labelled number inputs through the same property command.
#[semio_framework_async_macros::async_test]
async fn selected_geometry_exposes_every_coordinate_as_a_bound_number_input() {
    for (id, entity, action) in [("40", "surface", SET_SURFACE_PROPERTY_ACTION_ID), ("50", "fenestration", SET_FENESTRATION_PROPERTY_ACTION_ID)] {
        let mut model = crate::examples::demo::model();
        model.fenestrations.iter_mut().find(|row| row.id.0 == 50).unwrap().vertices_m = vec![[1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [3.0, 0.0, 3.0], [1.0, 0.0, 3.0]];
        let json = panel(&snapshot_of(&model), &[id], Locale::En);
        assert!(json.contains(&format!("energy-model-inspection.{entity}.vertices.input")));
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        for axis in ["x", "y", "z"] {
            let control = node_at(&tree, &format!("energy-model-inspection.{entity}.vertex.0.{axis}.input")).unwrap_or_else(|| panic!("{json}"));
            assert_eq!(control["component"]["kind"].as_str(), Some("number"));
            assert!(control["bindings"].to_string().contains(action));
            assert!(control["bindings"].to_string().contains(&format!("vertex:0:{axis}")));
        }
    }
}

/// ⛱️ Selecting a shade exposes its name, optical schedule and full polygon.
#[semio_framework_async_macros::async_test]
async fn shading_details_are_editable() {
    let mut model = crate::examples::demo::model();
    model.shading_surfaces.push(ShadingSurface { id: crate::model::EntityId(500), name: "Canopy".into(), vertices_m: vec![[0.0,0.0,3.0], [1.0,0.0,3.0], [1.0,1.0,3.0]], transmittance_schedule_id: None });
    let json = panel(&snapshot_of(&model), &["500"], Locale::De);
    for id in ["shading.name.input", "shading.transmittance.select", "shading.vertices.input", "shading.vertex.0.z.input"] {
        assert!(json.contains(&format!("energy-model-inspection.{id}")), "{json}");
    }
    assert!(json.contains(SET_SHADING_PROPERTY_ACTION_ID));
}

/// 🪑️ Space selection renders its own inspector rather than falling back to document summary.
#[semio_framework_async_macros::async_test]
async fn space_details_are_editable() {
    let mut model = crate::examples::demo::model();
    model.spaces.push(Space { id: crate::model::EntityId(501), name: "Office".into(), zone_id: crate::model::EntityId(1), floor_area_m2: 20.0 });
    let json = panel(&snapshot_of(&model), &["501"], Locale::En);
    for id in ["space.name.input", "space.zone.select", "space.floor-area.input"] {
        assert!(json.contains(&format!("energy-model-inspection.{id}")), "{json}");
    }
    assert!(json.contains(SET_SPACE_PROPERTY_ACTION_ID));
}

/// 💡️ Load selections expose reference and SI inputs rather than the model summary.
#[semio_framework_async_macros::async_test]
async fn loads_and_infiltration_expose_adjustable_details() {
    let equipment = english(&["60"]);
    for id in ["load.zone.select", "load.schedule.select", "load.wattsPerArea.input", "load.radiantFraction.slider", "load.latentFraction.slider"] {
        assert!(equipment.contains(&format!("energy-model-inspection.{id}")), "{equipment}");
    }
    let infiltration = english(&["61"]);
    for id in ["load.method.select", "load.designFlowAch.input", "load.effectiveLeakageAreaM2.input", "load.stackHeightM.input", "load.velocitySquaredTermCoefficient.input"] {
        assert!(infiltration.contains(&format!("energy-model-inspection.{id}")), "{infiltration}");
    }
    assert!(infiltration.contains(SET_LOAD_PROPERTY_ACTION_ID));
}

fn windowed_tree(snapshot: &EnergyModelSnapshot, ids: &[&str], requests: Vec<semio_plugin::TreeWindowRequest>) -> serde_json::Value {
    let view = semio_plugin::ViewModel { tree_windows: requests, ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let built = render(snapshot, &selecting(ids), &EnergyModelConfig::default(), None, Locale::En, &TreeWindows::for_body(&view, BODY_KEY)).expect("energy inspector assembly");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(built)).expect("energy inspector projection");
    serde_json::from_str(&json).expect("the inspector projection is JSON")
}

/// 🎯️ Every `(option id, action name, args)` the picker `key` offers, paging its window 16 rows at a time.
fn picker_choices(snapshot: &EnergyModelSnapshot, ids: &[&str], key: &str, total: usize) -> Vec<(String, String, serde_json::Value)> {
    let mut choices = Vec::new();
    for offset in (0..total as u32).step_by(16) {
        let request = semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: key.into(), open: Some(true), offset, rows: 16 };
        let page = windowed_tree(snapshot, ids, vec![request]);
        for row in node_at(&page, key).expect("the open picker")["children"].as_array().expect("open picker rows") {
            let option = row["key"].as_str().and_then(|row_key| row_key.strip_prefix(&format!("{key}.option."))).expect("option row key").to_owned();
            let target = &row["component"]["target"];
            choices.push((option, target["activation"].as_str().expect("the row names its action").to_owned(), target["args"].clone()));
        }
    }
    choices
}

fn action_args(args: &serde_json::Value) -> semio_plugin::DslValue {
    let entries = args.as_object().expect("the row carries an argument map").iter().map(|(key, value)| (key.clone(), semio_plugin::DslValue::String(value.as_str().map_or_else(|| value.to_string(), str::to_owned)))).collect();
    semio_plugin::DslValue::Object(entries)
}

/// 🎯️ LAW: a reference catalogue beyond the select capacity is a windowed picker spanning every target;
/// every row decodes through the action bridge to the command that re-points the reference.
#[semio_framework_async_macros::async_test]
async fn reference_catalogues_beyond_the_select_capacity_are_windowed_pickers_reaching_every_target() {
    let mut model = crate::examples::demo::model();
    for id in 1000..1130 {
        let mut construction = model.constructions[0].clone();
        construction.id = crate::model::EntityId(id);
        construction.name = format!("Construction {id}");
        model.constructions.push(construction);
    }
    model.surfaces.iter_mut().find(|row| row.id.0 == 40).unwrap().construction_id = crate::model::EntityId(1129);
    let snapshot = snapshot_of(&model);
    let total = model.constructions.len();
    let key = "energy-model-inspection.surface.construction";
    let closed = windowed_tree(&snapshot, &["40"], Vec::new());
    let picker = node_at(&closed, key).expect("the construction reference");
    assert_eq!(picker["component"]["type"].as_str(), Some("treeItem"), "{picker}");
    assert_eq!(picker["component"]["window"]["total"].as_u64(), Some(total as u64), "the window spans every construction");
    assert!(picker["component"]["description"].as_str().is_some_and(|text| text.contains("1129")), "the current choice is shown: {picker}");
    let choices = picker_choices(&snapshot, &["40"], key, total);
    let reached: std::collections::BTreeSet<String> = choices.iter().map(|(option, _, _)| option.clone()).collect();
    assert_eq!(reached, model.constructions.iter().map(|construction| construction.id.0.to_string()).collect(), "every construction is reachable");
    for (option, action, args) in &choices {
        assert_eq!(args["value"].as_str(), Some(option.as_str()), "the row carries its own id as the value");
        assert_eq!(args["field"].as_str(), Some("construction"));
    }
    let (_, action, args) = &choices[0];
    crate::editor_commands::args_bridge::command_from_action(action, Some(&action_args(args))).unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
}

/// 🌡️ LAW: the thermostat's zone reference past the select capacity is a picker whose rows carry the whole
/// setpoint payload and decode to a `SetThermostatSetpoints` naming the chosen zone.
#[semio_framework_async_macros::async_test]
async fn a_thermostat_zone_picker_decodes_every_zone_to_its_setpoint_command() {
    let mut model = crate::examples::demo::model();
    for id in 2000..2040 {
        let mut zone = model.zones[0].clone();
        zone.id = crate::model::EntityId(id);
        zone.name = format!("Zone {id}");
        model.zones.push(zone);
    }
    let snapshot = snapshot_of(&model);
    let total = model.zones.len();
    let choices = picker_choices(&snapshot, &["62"], "energy-model-inspection.thermostat.zone", total);
    assert_eq!(choices.len(), total, "every zone is reachable");
    for (option, action, args) in &choices {
        let command = crate::editor_commands::args_bridge::command_from_action(action, Some(&action_args(args))).unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        let crate::editor_commands::EnergyModelEditorCommand::SetThermostatSetpoints { zone, .. } = command else { panic!("a zone pick must emit a thermostat command") };
        assert_eq!(zone.to_string(), *option);
    }
}

/// 🌡️ The zone selector carries the typed replacement through the original action binding.
#[semio_framework_async_macros::async_test]
async fn thermostat_zone_selector_round_trips_the_reference() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🌡️thermostat-zone/🔣️.json")).unwrap();
    let json = english(&["62"]);
    let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
    let control = node_at(&tree, "energy-model-inspection.thermostat.zone.select").unwrap();
    let command = bridged(control, &law["replacement"].to_string());
    let crate::editor_commands::EnergyModelEditorCommand::SetThermostatSetpoints { zone, .. } = command else { panic!("zone selector must emit a thermostat command") };
    assert_eq!(u64::from(zone), law["replacement"].as_u64().unwrap());
}

//#region 🗂️SchemaDrivenForms
fn with_humidistat() -> EnergyModelSnapshot {
    let mut model = crate::examples::demo::model();
    model.schedules.constants.push(crate::schedule::ConstantSchedule { id: crate::schedule::ScheduleId(900), value: 0.3 });
    model.humidistats.push(crate::model::Humidistat { id: crate::model::EntityId(901), zone_id: crate::model::EntityId(1), humidifying_setpoint_schedule_id: crate::schedule::ScheduleId(900), dehumidifying_setpoint_schedule_id: crate::schedule::ScheduleId(900), humidifying_throttle_range: 0.05, dehumidifying_throttle_range: 0.05 });
    snapshot_of(&model)
}

/// 🧬️ A family without a hand-written section gets its form from its rows and mutation schemas: references are
/// pickers, the shown unit is the schema's, every control dispatches the one field verb, and delete is offered.
#[semio_framework_async_macros::async_test]
async fn a_family_without_a_hand_written_section_is_edited_from_its_schema() {
    let json = panel(&with_humidistat(), &["901"], Locale::En);
    assert_eq!(component_at(&json, "energy-model-inspection.entity.zone_id.select"), "select", "{json}");
    assert_eq!(component_at(&json, "energy-model-inspection.entity.humidifying_setpoint_schedule_id.select"), "select");
    assert_eq!(component_at(&json, "energy-model-inspection.entity.humidifying_throttle_range.input"), "input");
    assert!(json.contains("(%)"), "the schema's display unit: {json}");
    assert!(json.contains("set-entity-field"), "{json}");
    assert!(json.contains("delete-entity"), "{json}");
    let german = panel(&with_humidistat(), &["901"], Locale::De);
    assert!(german.contains("Befeuchtungs-Proportionalbereich"), "{german}");
}

/// 🚦️ The simulation note follows the engine declaration.
#[semio_framework_async_macros::async_test]
async fn an_ignored_family_says_so_in_both_languages() {
    assert!(panel(&with_humidistat(), &["901"], Locale::En).contains("Not yet used by the simulation"));
    assert!(panel(&with_humidistat(), &["901"], Locale::De).contains("Noch nicht von der Simulation verwendet"));
}

/// 🩺️ The summary lists live problems, and a problem row picks the entity it names.
#[semio_framework_async_macros::async_test]
async fn a_problem_row_selects_the_offending_entity() {
    let mut model = crate::examples::demo::model();
    model.surfaces[0].construction_id = crate::model::EntityId(9_999);
    let json = panel(&snapshot_of(&model), &[], Locale::En);
    let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
    let row = node_at(&tree, "energy-model-inspection.problems.0").unwrap_or_else(|| panic!("{json}"));
    assert!(row.to_string().contains("9999"), "{row}");
    let target = row["component"]["target"].to_string();
    assert!(target.contains("interactionSelect") && target.contains("surface") && target.contains("40"), "{target}");
}
//#endregion 🗂️SchemaDrivenForms

/// 🏷️ Choice labels are words of the reader's language, never the stored ids.
#[semio_framework_async_macros::async_test]
async fn closed_vocabularies_are_labelled_in_both_languages() {
    for (locale, class, roughness, gas) in [(Locale::En, "Exterior wall", "Medium rough", "Air"), (Locale::De, "Außenwand", "Mittelrau", "Luft")] {
        assert!(panel(&demo(), &["40"], locale).contains(class), "{class}");
        assert!(panel(&demo(), &["10"], locale).contains(roughness), "{roughness}");
        assert!(panel(&demo(), &["23"], locale).contains(gas), "{gas}");
    }
}

/// 🧩️ A member without a catalogue family is picked, never typed: known components and one new one.
#[semio_framework_async_macros::async_test]
async fn plant_equipment_is_picked_from_a_list_in_both_languages() {
    let mut model = crate::examples::demo::model();
    for (id, equipment) in [(900, 901), (902, 903)] {
        model.plant_loops.push(crate::model::PlantLoopConfig { id: crate::model::EntityId(id), name: format!("Loop {id}"), loop_type: crate::model::PlantLoopType::Heating, supply_temperature_c: 55.0, return_temperature_c: 45.0, design_flow_kg_s: 2.0, equipment_ids: vec![crate::model::EntityId(equipment)] });
    }
    let snapshot = snapshot_of(&model);
    for (locale, known, new) in [(Locale::En, "Component 903", "New: Component 904"), (Locale::De, "Komponente 903", "Neu: Komponente 904")] {
        let json = panel(&snapshot, &["900"], locale);
        assert_eq!(component_at(&json, "energy-model-inspection.entity.equipment_ids.add.select"), "select");
        assert!(json.contains(known) && json.contains(new), "{json}");
    }
}


#[semio_framework_async_macros::async_test]
async fn surface_inspection_shows_the_rendered_area_in_both_unit_systems() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/surface-area.json")).unwrap();
    let mut model = crate::examples::demo::model();
    for (key, valid) in [("valid", true), ("invalid", false)] {
        model.surfaces[0].vertices_m = law[key].as_array().unwrap().iter().map(|point| {
            [point[0].as_f64().unwrap(), 0.0, point[1].as_f64().unwrap()]
        }).collect();
        let snapshot = snapshot_of(&model);
        for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
            for (unit_system, amount) in [("si", "10.00"), ("ip", "107.64")] {
                let config = EnergyModelConfig { unit_system: unit_system.into(), ..Default::default() };
                let json = panel_with(&snapshot, &["40"], &config, locale);
                let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
                let area = node_at(&tree, "energy-model-inspection.surface.area").unwrap().to_string();
                let expected = if valid { amount } else { law["label"][language].as_str().unwrap() };
                assert!(area.contains(expected), "{area}");
            }
        }
    }
}


#[semio_framework_async_macros::async_test]
async fn inspector_selects_the_first_live_target_including_typed_doors() {
    let law: serde_json::Value = serde_json::from_str(include_str!("door-selection.json")).unwrap();
    let mut model = crate::examples::demo::model();
    let host = model.fenestrations[0].surface_id;
    let door_name = law["doorName"].as_str().unwrap();
    model.doors.push(crate::model::Door { id: crate::model::EntityId(50), name: door_name.into(), surface_id: host, construction_id: crate::model::EntityId(30), area_m2: 2.0, height_m: 2.0, sill_height_m: 0.0, vertices_m: Vec::new() });
    let snapshot = snapshot_of(&model);
    for row in law["cases"].as_array().unwrap() {
        let ids: Vec<_> = row["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
        let section = row["section"].as_str().unwrap();
        for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
            let json = panel(&snapshot, &ids, locale);
            let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
            let suffix = match section {
                "door" => "door.name",
                "fenestration" => "fenestration.u-value.input",
                "surface" => "surface.name.input",
                "site" => "site.north-axis.input",
                _ => panic!("unknown fixture section: {section}"),
            };
            let key = format!("energy-model-inspection.{suffix}");
            assert!(node_at(&tree, &key).is_some(), "{ids:?}: expected {key}");
            let shown_door = node_at(&tree, "energy-model-inspection.door.name");
            assert_eq!(shown_door.is_some(), section == "door", "{ids:?}: {section}");
            if let Some(door) = shown_door {
                assert!(door.to_string().contains(door_name), "{door}");
                assert!(json.contains(law["title"][language].as_str().unwrap()), "{json}");
                assert_eq!(component_at(&json, "energy-model-inspection.door.name"), "treeItem");
                assert!(!json.contains("set-door"), "{json}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn empty_or_nonfinite_thermostat_throttle_is_refused_by_its_actual_control_binding() {
    for locale in [Locale::En, Locale::De] {
        for unit_system in ["si", "ip"] {
            let config = EnergyModelConfig { unit_system: unit_system.into(), ..Default::default() };
            let json = panel_with(&demo(), &["62"], &config, locale);
            let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
            for key in ["energy-model-inspection.thermostat.heating-throttle.input", "energy-model-inspection.thermostat.cooling-throttle.input"] {
                let control = node_at(&tree, key).unwrap_or_else(|| panic!("{json}"));
                for value in ["", "NaN", "inf"] {
                    let fault = bridged_result(control, value).expect_err("invalid throttle must not become a default");
                    assert_eq!(fault.code.as_str(), "energy.thermostat.invalid-throttle");
                    assert!(fault.param("en").is_some());
                    assert!(fault.param("de").is_some());
                }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn ip_numeric_binding_carries_exact_original_and_submitted_text() {
    let mut model = crate::examples::bestest_650::model();
    model.mechanical_ventilations[0].design_flow_m3_s = 0.000123456789123;
    let snapshot = snapshot_of(&model);
    let config = EnergyModelConfig { unit_system: "ip".into(), ..Default::default() };
    for locale in [Locale::En, Locale::De] {
        let json = panel_with(&snapshot, &["64"], &config, locale);
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let control = node_at(&tree, "energy-model-inspection.entity.design_flow_m3_s.input").unwrap_or_else(|| panic!("{json}"));
        let shown = control["component"]["value"].as_str().unwrap();
        match bridged(control, shown) {
            crate::editor_commands::EnergyModelEditorCommand::SetEntityField { target, field, typed, held, unit, original, .. } => {
                assert_eq!(target, "64");
                assert_eq!(field, "design_flow_m3_s");
                assert_eq!(typed.as_deref(), Some(shown));
                assert!(held.is_some());
                assert!(unit.is_some());
                assert_eq!(original.as_deref(), Some("0.000123456789123"));
            }
            command => panic!("{command:?}"),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn infiltration_flow_area_control_keeps_precise_si_and_ip_steps() {
    let mut model = crate::examples::demo::model();
    model.infiltrations.iter_mut().find(|row| row.id.0 == 61).unwrap().flow_per_exterior_area_m3_s_m2 = 0.00018;
    let snapshot = snapshot_of(&model);
    for (system, expected_step, expected_shown) in [("si", 2.777777777777778e-05, "0.00018"), ("ip", 0.001, "0.03543307")] {
        let config = EnergyModelConfig { unit_system: system.into(), ..Default::default() };
        let json = panel_with(&snapshot, &["61"], &config, Locale::En);
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let control = node_at(&tree, "energy-model-inspection.load.flowPerExteriorAreaM3SM2.input").unwrap();
        assert_eq!(control["component"]["value"].as_str(), Some(expected_shown));
        assert!((control["component"]["step"].as_f64().unwrap() - expected_step).abs() < 1e-14);
        match bridged(control, expected_shown) {
            crate::editor_commands::EnergyModelEditorCommand::SetLoadProperty { load, property, value } => {
                assert_eq!(load, 61);
                assert_eq!(property, "flowPerExteriorAreaM3SM2");
                assert_eq!(value.parse::<f64>().unwrap(), 0.00018);
            }
            command => panic!("{command:?}"),
        }
        let nudged = (expected_shown.parse::<f64>().unwrap() + expected_step).to_string();
        match bridged(control, &nudged) {
            crate::editor_commands::EnergyModelEditorCommand::SetLoadProperty { value, .. } => {
                let expected = 0.00018 + if system == "si" { expected_step } else { 0.001 * 0.00508 };
                assert!((value.parse::<f64>().unwrap() - expected).abs() < 1e-9);
            }
            command => panic!("{command:?}"),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn infiltration_preview_uses_the_selected_gross_area_and_rate() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/infiltration-preview.json")).unwrap();
    let mut model = crate::examples::demo::model();
    let zone_id = crate::model::EntityId(law["zone"].as_u64().unwrap() as u32);
    let zone = model.zones.iter_mut().find(|row| row.id == zone_id).unwrap();
    zone.volume_m3 = law["volumeM3"].as_f64().unwrap();
    let mut other_zone = zone.clone();
    other_zone.id = crate::model::EntityId(2);
    other_zone.name = "Other zone".into();
    model.zones.push(other_zone);
    let template = model.surfaces[0].clone();
    model.fenestrations.clear();
    model.surfaces = law["surfaces"].as_array().unwrap().iter().enumerate().map(|(index, source)| {
        let mut row = template.clone();
        row.id = crate::model::EntityId(1000 + index as u32);
        row.zone_id = crate::model::EntityId(source["zone"].as_u64().unwrap() as u32);
        row.class = serde_json::from_value(source["class"].clone()).unwrap();
        row.outside_boundary_condition = serde_json::from_value(source["boundary"].clone()).unwrap();
        row.vertices_m = serde_json::from_value(source["vertices"].clone()).unwrap();
        row
    }).collect();
    let config = EnergyModelConfig { unit_system: "si".into(), ..Default::default() };
    for row in law["cases"].as_array().unwrap() {
        let load = model.infiltrations.iter_mut().find(|row| row.id.0 == 61).unwrap();
        load.zone_id = zone_id;
        load.method = serde_json::from_value(row["method"].clone()).unwrap();
        load.flow_per_exterior_area_m3_s_m2 = law["rate"].as_f64().unwrap();
        let snapshot = snapshot_of(&model);
        for locale in [Locale::En, Locale::De] {
            let json = panel_with(&snapshot, &["61"], &config, locale);
            let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
            for (key, value) in [("area", "areaM2"), ("flow", "flowM3H"), ("ach", "ach")] {
                let item = node_at(&tree, &format!("energy-model-inspection.infiltration.design.{key}")).unwrap();
                assert!(item.to_string().contains(&format!("\"{}\"", row[value].as_f64().unwrap())), "{item}");
            }
            assert!(json.contains(if locale == Locale::En { "From drawn surfaces at full schedule" } else { "Aus gezeichneten Flächen bei vollem Zeitplan" }));
        }
    }
}
