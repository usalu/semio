//! 🔍️ Energy model editor panel — the inspection panel: real editable controls for whatever the
//! framework-owned `"energyModel"` selection resolves to (a surface, a window, a zone, a material, a
//! glazing/gas material, a construction, a thermostat), or the document + site summary when nothing
//! is selected.
//!
//! The body is a `Component::Tree` built through [`PanelTreeBuilder`]: each section holds
//! `treeItem` rows, and every editable control is the **child** of its row (`collectTreeItemControls`
//! in the React interpreter). Read-only facts use [`tree_item_desc`]; verbs and layer removes use
//! [`tree_item_with_action`].
//!
//! 🎛️ Every control binds one `set-*-property` command with the argument map `{field, id}`; the host merges the
//! control's own value under `value`, so one flat `{field, id, value}` payload covers every field of every entity kind
//! and no per-field action has to be declared. `args_bridge::command_from_action` reads `field` back as `property` and
//! `id` as the entity id. Read-only rows (ids, areas, tilts, construction layers) are `field > ui::text`.
//!
//! 🎚️ Sliders and number fields bind `Trigger::Change` and ride the framework scrub (design §13.1 of ticket
//! 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING): a press previews its value and commits ONE transaction of the absolute
//! `change-*` leaf on release. Name fields bind `Trigger::Commit` with the blur policy: one edit per rename.

use crate::editor_interaction::{ENERGY_GRANULARITY_SCHEDULE, 
    energy_target_id, EnergyModelInteractionSnapshot, ENERGY_GRANULARITY_CONSTRUCTION, ENERGY_GRANULARITY_FENESTRATION, ENERGY_GRANULARITY_GAS_MATERIAL, ENERGY_GRANULARITY_GLAZING_MATERIAL, ENERGY_GRANULARITY_MATERIAL,
    ENERGY_GRANULARITY_HVAC, ENERGY_GRANULARITY_LOAD, ENERGY_GRANULARITY_SHADING, ENERGY_GRANULARITY_SPACE, ENERGY_GRANULARITY_SURFACE, ENERGY_GRANULARITY_THERMOSTAT, ENERGY_GRANULARITY_ZONE,
};
use crate::editor_config::EnergyModelConfig;
use crate::editor_config::display_units::{Dimension, UnitSystem};
use crate::editor_config::unit_system;
use crate::editor_interaction::catalogue::findings::cache::RevisionKey;
use crate::editor_config::{result_field, ResultField};
use crate::editor_commands::{
    energy_model_action, gas_kind_id, outside_boundary_kind_id, surface_class_id, surface_roughness_id, ui_label, DELETE_SURFACE_ACTION_ID, DELETE_ZONE_ACTION_ID, GAS_KIND_IDS, OUTSIDE_BOUNDARY_KIND_IDS,
    SET_CONSTRUCTION_PROPERTY_ACTION_ID, SET_FENESTRATION_PROPERTY_ACTION_ID, SET_GAS_MATERIAL_PROPERTY_ACTION_ID, SET_LOAD_PROPERTY_ACTION_ID, SET_SHADING_PROPERTY_ACTION_ID, SET_HVAC_PROPERTY_ACTION_ID, SET_SPACE_PROPERTY_ACTION_ID, SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID, SET_MATERIAL_PROPERTY_ACTION_ID, SET_SITE_ACTION_ID,
    SET_SURFACE_PROPERTY_ACTION_ID, SET_THERMOSTAT_SETPOINTS_ACTION_ID, SET_ZONE_PROPERTY_ACTION_ID, SURFACE_CLASS_IDS, SURFACE_ROUGHNESS_IDS,
};
use crate::editor_edit::windows::simulation::SET_RESULT_FIELD_ACTION_ID;
use crate::model::{Construction, Fenestration, GasMaterial, GlazingMaterial, Material, ShadingSurface, Space, Surface, Thermostat, Zone};
use crate::snapshot::state::EnergyRowsView;
use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::plugin_app_close_prelude::{InputKind};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::ActionId;
use semio_plugin::BuiltNode;
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::Trigger;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiMapBuilder;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::reference_picker_item;
use semio_plugin::REFERENCE_SELECT_ITEMS_MAX;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_ui_contract as ui;

#[path = "🗂️entities/🦀️.rs"]
mod entities;
#[path = "🌬️air-design/🦀️.rs"]
mod air_design;
#[path = "📈️schedule-profile/🦀️.rs"]
mod schedule_profile;
#[path = "📐️units/🦀️.rs"]
mod units;

//#region 🔖️Constants
pub const BODY_KEY: &str = "energy.model.inspection";
const ROOT: &str = "energy-model-inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(BODY_KEY.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🗣️Language
fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    if locale == Locale::De {
        de
    } else {
        en
    }
}
//#endregion 🗣️Language

//#region 🔖️Admission
fn ui_error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "energy inspector admission failed")
}

fn ui_text(value: impl AsRef<str>) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value.as_ref()).ok_or_else(|| ui_error("ui.text"))
}

fn ui_value_text(value: impl AsRef<str>) -> UiAssemblyResult<UiValue> {
    ui_text(value).map(UiValue::Text)
}

fn ui_id<B: HasBase>(builder: B, id: impl AsRef<str>) -> UiAssemblyResult<B> {
    builder.try_id(id).map_err(|_| ui_error("ui.node.id"))
}

fn ui_build<B: Buildable>(builder: B) -> UiAssemblyResult<BuiltNode> {
    builder.try_build().map_err(|_| ui_error("ui.node.build"))
}

fn push(rows: &mut UiFixedList<BuiltNode>, node: UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
    rows.try_push(node?).map_err(|_| ui_error("ui.fixed-capacity"))
}
//#endregion 🔖️Admission

//#region 🔖️Layout
/// 🧾️ One labelled tree row whose inline control the interpreter mounts in `TreeDataItem.control`.
fn control_row(row_id: &str, label: &str, mut control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let label = ui_label(label)?;
    control.accessibility.label = Some(label.clone());
    let row = ui_id(ui::tree_item(label), row_id)?;
    ui_build(row.try_child(control).map_err(|_| ui_error("ui.node.child"))?)
}

/// 🔘️ One activatable tree row — delete verbs and construction layer removes.
fn action_button(id: &str, label: &str, action: (ActionId, Option<UiValue>)) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_action(id, ui_label(label)?, None, action)
}
//#endregion 🔖️Layout

//#region 🔖️Controls
/// 🎛️ The argument map every property control carries: the edited field and the entity it addresses.
/// `UiMapBuilder` admits keys in ascending order only (`field` < `id`); the control's own value
/// arrives as `value` from the host, so it is deliberately ABSENT here — authoring one would be
/// overwritten by the merge.
fn patch_args(field_name: &str, id: &str) -> UiAssemblyResult<UiValue> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    args.push("field".into(), ui_value_text(field_name)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    args.push("id".into(), ui_value_text(id)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    Ok(UiValue::Map(args.finish()))
}

fn bind<B: HasBase>(builder: B, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<B> {
    bind_on(builder, Trigger::Change, action, field_name, id)
}

fn bind_on<B: HasBase>(builder: B, trigger: Trigger, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<B> {
    let (action, args) = energy_model_action(action, Some(patch_args(field_name, id)?))?;
    match args {
        Some(args) => builder.try_on_with(trigger, action, args).map_err(|_| ui_error("ui.control.binding")),
        None => builder.try_on(trigger, action).map_err(|_| ui_error("ui.control.binding")),
    }
}

fn read_only_row(suffix: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{suffix}"), ui_label(label)?, Some(value.to_string()))
}

fn number_row(suffix: &str, label: &str, value: f64, step: f64, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let control = ui_id(ui::input(InputKind::Number).value(ui_text(format!("{}", (value * 1e6).round() / 1e6))?).step(step), format!("{row_id}.input"))?;
    control_row(&row_id, label, ui_build(bind(control, action, field_name, id)?)?)
}

/// 📏️ A number row of a dimensional value held in SI, shown and typed in `system`.
#[allow(clippy::too_many_arguments)]
fn unit_row(suffix: &str, name: &str, dimension: Dimension, value: f64, step: f64, action: &str, field_name: &str, id: &str, system: UnitSystem) -> UiAssemblyResult<BuiltNode> {
    units::number_row(suffix, name, dimension, value, step, Trigger::Change, units::Target { system, action, field: field_name, id: Some(id) })
}

/// ✍️ A name field commits once on blur or Enter (`Trigger::Commit`), never per keystroke — one edit per rename.
fn text_row(suffix: &str, label: &str, value: &str, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let control = ui_id(ui::input(InputKind::Text).value(ui_text(value)?).commit(ui_text("blur")?), format!("{row_id}.input"))?;
    control_row(&row_id, label, ui_build(bind_on(control, Trigger::Commit, action, field_name, id)?)?)
}

fn slider_row(suffix: &str, label: &str, value: f64, bounds: (f64, f64, f64), action: &str, field_name: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let (minimum, maximum, step) = bounds;
    let control = ui_id(ui::slider(value).min(minimum).max(maximum).step(step), format!("{row_id}.slider"))?;
    control_row(&row_id, label, ui_build(bind(control, action, field_name, id)?)?)
}

fn toggle_row(suffix: &str, label: &str, on: bool, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let control = ui_id(ui::toggle(on).text(ui_label(label)?), format!("{row_id}.toggle"))?;
    control_row(&row_id, label, ui_build(bind(control, action, field_name, id)?)?)
}

fn select_row(suffix: &str, label: &str, value: &str, options: Vec<(String, String)>, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let mut control = ui_id(ui::select(ui_text(value)?), format!("{row_id}.select"))?;
    for (option, option_label) in options {
        control = control.try_item(ui_text(option)?, ui_label(option_label)?).map_err(|_| ui_error("ui.select.item"))?;
    }
    control_row(&row_id, label, ui_build(bind(control, action, field_name, id)?)?)
}

/// 🎯️ One reference to another entity: a select while every valid target fits it, otherwise a windowed
/// picker over all of them — never a truncated list or an id to type.
fn reference_row(windows: &TreeWindows<'_>, suffix: &str, label: &str, value: &str, options: Vec<(String, String)>, action: &str, field_name: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    if options.len() <= REFERENCE_SELECT_ITEMS_MAX {
        return select_row(suffix, label, value, options, action, field_name, id);
    }
    reference_picker_item(windows, &format!("{ROOT}.{suffix}"), ui_label(label)?, value, &options, |option| {
        let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
        for (key, entry) in [("field", field_name), ("id", id), ("value", option)] {
            args.push(key.into(), ui_value_text(entry)?).map_err(|_| ui_error("ui.value.map.entry"))?;
        }
        energy_model_action(action, Some(UiValue::Map(args.finish())))
    })
}
//#endregion 🔖️Controls

//#region 🔖️Options
fn construction_options(model: &EnergyRowsView<'_>) -> Vec<(String, String)> {
    model.constructions.native().map(|construction| (energy_target_id(construction.id), construction.name.get().clone())).collect()
}

/// 🏠️ The zones a reference select offers — read from the cheap native fields.
fn zone_options(model: &EnergyRowsView<'_>) -> Vec<(String, String)> {
    model.zones.native().map(|zone| (energy_target_id(zone.id), zone.name.get().clone())).collect()
}

/// 🟫️ The surfaces a reference select offers — read like [`zone_options`].
fn surface_options(model: &EnergyRowsView<'_>) -> Vec<(String, String)> {
    model.surfaces.native().map(|surface| (energy_target_id(surface.id), surface.name.get().clone())).collect()
}

/// 🧊️ A window's glazing stack is optional, so its select carries an explicit empty option that
/// clears the binding — an empty `value` is exactly what `set_fenestration_property` reads as
/// `clear-fenestration-glazing-construction`.
fn glazing_construction_options(model: &EnergyRowsView<'_>, locale: Locale) -> Vec<(String, String)> {
    let mut options = vec![(String::new(), say(locale, "None (simple glazing)", "Keine (einfache Verglasung)").to_string())];
    options.extend(construction_options(model));
    options
}

/// 🏷️ Each id of a closed vocabulary with its label in the reader's language, by position.
fn labelled_options<const N: usize>(ids: &[&str], locale: Locale, en: [&str; N], de: [&str; N]) -> Vec<(String, String)> {
    let labels = if locale == Locale::De { de } else { en };
    ids.iter().zip(labels).map(|(id, label)| ((*id).to_string(), label.to_string())).collect()
}

fn class_options(locale: Locale) -> Vec<(String, String)> {
    labelled_options(
        SURFACE_CLASS_IDS,
        locale,
        ["Exterior wall", "Interior wall", "Roof", "Ceiling", "Floor", "Between zones", "Adiabatic", "Ground contact"],
        ["Außenwand", "Innenwand", "Dach", "Decke", "Boden", "Zwischen Zonen", "Adiabat", "Erdberührt"],
    )
}

/// 🚧️ The boundary kinds a select alone can apply. `interzone` is deliberately ABSENT: it needs a
/// partner surface, which a one-value control cannot carry, so `OutsideBoundary::from_parts` refused
/// every pick of it (review finding 2). The partner select below is what makes a surface interzone —
/// and picking any kind here on a surface that already IS interzone keeps its neighbour, because
/// `set_surface_property` carries the held partner forward.
fn boundary_options(locale: Locale) -> Vec<(String, String)> {
    let options = labelled_options(OUTSIDE_BOUNDARY_KIND_IDS, locale, ["Outdoor air", "Ground", "Other side temperature", "Adiabatic", "Adjacent zone"], ["Außenluft", "Erdreich", "Temperatur der Gegenseite", "Adiabat", "Angrenzende Zone"]);
    options.into_iter().filter(|(id, _)| id != "interzone").collect()
}

/// 🏞️ The other surfaces of the model — the interzone partner picker's options. A surface is never
/// offered its own id.
fn partner_options(model: &EnergyRowsView<'_>, surface: &Surface) -> Vec<(String, String)> {
    model.surfaces.native().filter(|entry| entry.id != surface.id).map(|entry| (energy_target_id(entry.id), entry.name.get().clone())).collect()
}

fn roughness_options(locale: Locale) -> Vec<(String, String)> {
    labelled_options(SURFACE_ROUGHNESS_IDS, locale, ["Very rough", "Rough", "Medium rough", "Medium smooth", "Smooth", "Very smooth"], ["Sehr rau", "Rau", "Mittelrau", "Mittelglatt", "Glatt", "Sehr glatt"])
}

fn gas_options(locale: Locale) -> Vec<(String, String)> {
    labelled_options(GAS_KIND_IDS, locale, ["Air", "Argon", "Krypton", "Xenon"], ["Luft", "Argon", "Krypton", "Xenon"])
}

/// 🧱️ Every catalogue entry a construction layer may name, grouped by catalogue in the label so a
/// reader can tell an opaque material from a pane or a gas gap. Only the OPAQUE ones can be added or
/// exchanged (`add-construction-layer` admits nothing else), but a glazing or gas layer already in
/// the stack still has to display its own name, so all three are offered and the editor refuses a
/// non-opaque pick loudly.
fn layer_options(model: &EnergyRowsView<'_>, locale: Locale) -> Vec<(String, String)> {
    let mut options: Vec<(String, String)> = model.materials.native().map(|material| (energy_target_id(material.id), material.name.get().clone())).collect();
    options.extend(model.glazing_materials.native().map(|material| (energy_target_id(material.id), format!("{} · {}", material.name.get(), say(locale, "glazing", "Verglasung")))));
    options.extend(model.gas_materials.native().map(|material| (energy_target_id(material.id), format!("{} · {}", material.name.get(), say(locale, "gas", "Gas")))));
    options
}

fn schedule_options(model: &EnergyRowsView<'_>) -> Vec<(String, String)> {
    let schedules = model.schedules;
    schedules
        .constants
        .iter()
        .map(|schedule| (schedule.id.0.to_string(), format!("{} · {}", schedule.id.0, schedule.value)))
        .chain(schedules.daily.iter().map(|schedule| schedule.id).chain(schedules.weekly.iter().map(|schedule| schedule.id)).chain(schedules.annual.iter().map(|schedule| schedule.id)).chain(schedules.time_series.iter().map(|schedule| schedule.id)).map(|id| (id.0.to_string(), id.0.to_string())))
        
        .collect()
}
//#endregion 🔖️Options

//#region 🔖️Geometry
/// 📐️ The drawn surface area and outward orientation of the selected outline.
fn surface_geometry(model: &EnergyRowsView<'_>, surface: &Surface) -> Option<(f64, f64, f64)> {
    let normal = crate::geometry::polygon_normal(&surface.vertices_m);
    let area = crate::geometry::rendered_surface_area_m2(&surface.vertices_m, normal)?;
    let orientation = crate::geometry::surface_tilt_azimuth(normal, model.site.north_axis_deg);
    Some((area, orientation.tilt_deg, orientation.azimuth_deg))
}
//#endregion 🔖️Geometry

//#region 🔖️Sections
fn surface_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, surface: &Surface, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(surface.id);
    let (area, tilt, azimuth) = match surface_geometry(model, surface) {
        Some((area, tilt, azimuth)) => (format!("{:.2}", system.convert(Dimension::Area, area)), format!("{tilt:.1}"), format!("{azimuth:.1}")),
        None => {
            let unavailable = say(locale, "Unavailable", "Nicht verfügbar");
            (say(locale, "Area unavailable", "Fläche nicht verfügbar").into(), unavailable.into(), unavailable.into())
        }
    };
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("surface.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("surface.name", say(locale, "Name", "Bezeichnung"), &surface.name, SET_SURFACE_PROPERTY_ACTION_ID, "name", &id))?;
    push(&mut rows, select_row("surface.class", say(locale, "Class", "Klasse"), surface_class_id(surface.class), class_options(locale), SET_SURFACE_PROPERTY_ACTION_ID, "class", &id))?;
    push(
        &mut rows,
        select_row(
            "surface.boundary",
            say(locale, "Boundary", "Randbedingung"),
            outside_boundary_kind_id(surface.outside_boundary_condition.kind()),
            boundary_options(locale),
            SET_SURFACE_PROPERTY_ACTION_ID,
            "boundary",
            &id,
        ),
    )?;
    let zones = zone_options(model);
    push(&mut rows, reference_row(windows, "surface.zone", say(locale, "Thermal zone", "Thermische Zone"), &energy_target_id(surface.zone_id), zones, SET_SURFACE_PROPERTY_ACTION_ID, "zone", &id))?;
    let partners = partner_options(model, surface);
    if !partners.is_empty() {
        let held = surface.outside_boundary_condition.interzone_partner().map(energy_target_id).unwrap_or_default();
        push(&mut rows, reference_row(windows, "surface.partner", say(locale, "Interzone partner", "Nachbarfläche"), &held, partners, SET_SURFACE_PROPERTY_ACTION_ID, "interzonePartner", &id))?;
    }
    push(
        &mut rows,
        reference_row(
            windows,
            "surface.construction",
            say(locale, "Construction", "Konstruktion"),
            &energy_target_id(surface.construction_id),
            construction_options(model),
            SET_SURFACE_PROPERTY_ACTION_ID,
            "construction",
            &id,
        ),
    )?;
    push(&mut rows, toggle_row("surface.sun-exposed", say(locale, "Sun exposed", "Besonnt"), surface.sun_exposed, SET_SURFACE_PROPERTY_ACTION_ID, "sunExposed", &id))?;
    push(&mut rows, toggle_row("surface.wind-exposed", say(locale, "Wind exposed", "Windexponiert"), surface.wind_exposed, SET_SURFACE_PROPERTY_ACTION_ID, "windExposed", &id))?;
    push(&mut rows, number_row("surface.multiplier", say(locale, "Multiplier", "Multiplikator"), f64::from(surface.multiplier), 1.0, SET_SURFACE_PROPERTY_ACTION_ID, "multiplier", &id))?;
    push(&mut rows, read_only_row("surface.area", &units::caption(say(locale, "Area", "Fläche"), Dimension::Area, system), area))?;
    push(&mut rows, read_only_row("surface.tilt", say(locale, "Tilt (°)", "Neigung (°)"), tilt))?;
    push(&mut rows, read_only_row("surface.azimuth", say(locale, "Azimuth (°)", "Azimut (°)"), azimuth))?;
    Ok(rows)
}

/// 🪟️ Windowed coordinate rows keep arbitrary polygon sizes inside the shared tree capacity.
fn geometry_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, entity: &str, id: &str, vertices: &[[f64; 3]], action: &str, locale: Locale, system: UnitSystem) -> UiAssemblyResult<PanelTreeBuilder> {
    let polygon = vertices.iter().map(|vertex| format!("{},{},{}", vertex[0], vertex[1], vertex[2])).collect::<Vec<_>>().join("; ");
    let builder = if UiText::try_from_str(&polygon).is_some() {
        let mut rows = UiFixedList::default();
        push(&mut rows, units::text_row(&format!("{entity}.vertices"), say(locale, "Polygon: x,y,z; …", "Polygon: x,y,z; …"), Dimension::Length, &polygon, units::Target { system, action, field: "vertices", id: Some(id) }))?;
        builder.section(format!("{ROOT}.{entity}.polygon"), Some(ui_label(say(locale, "Polygon", "Polygon"))?), true, rows)?
    } else { builder };
    builder.window_indexed_section(
        windows,
        &format!("{ROOT}.{entity}.geometry"),
        Some(ui_label(units::caption(say(locale, "Vertices", "Eckpunkte"), Dimension::Length, system))?),
        true,
        vertices.len().saturating_mul(3),
        |coordinate| {
            let index = coordinate / 3;
            let axis_index = coordinate % 3;
            let axis = ["x", "y", "z"][axis_index];
            unit_row(&format!("{entity}.vertex.{index}.{axis}"), &format!("{} {} · {axis}", say(locale, "Vertex", "Eckpunkt"), index + 1), Dimension::Length, vertices[index][axis_index], 0.01, action, &format!("vertex:{index}:{axis}"), id, system)
        },
    )
}

fn fenestration_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, window: &Fenestration, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(window.id);
    let action = SET_FENESTRATION_PROPERTY_ACTION_ID;
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("fenestration.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("fenestration.name", say(locale, "Name", "Bezeichnung"), &window.name, action, "name", &id))?;
    let surfaces = surface_options(model);
    push(&mut rows, reference_row(windows, "fenestration.surface", say(locale, "Surface", "Fläche"), &energy_target_id(window.surface_id), surfaces, action, "surface", &id))?;
    push(&mut rows, unit_row("fenestration.u-value", say(locale, "U-value", "U-Wert"), Dimension::Transmittance, window.u_value_w_m2k, 0.1, action, "uValueWM2K", &id, system))?;
    push(&mut rows, slider_row("fenestration.shgc", say(locale, "SHGC", "g-Wert"), window.shgc, (0.0, 1.0, 0.01), action, "shgc", &id))?;
    push(&mut rows, slider_row("fenestration.vlt", say(locale, "VLT", "Lichttransmission"), window.vlt, (0.0, 1.0, 0.01), action, "vlt", &id))?;
    push(&mut rows, unit_row("fenestration.area", say(locale, "Area", "Fläche"), Dimension::Area, window.area_m2, 0.1, action, "areaM2", &id, system))?;
    push(&mut rows, unit_row("fenestration.height", say(locale, "Height", "Höhe"), Dimension::Length, window.height_m, 0.05, action, "heightM", &id, system))?;
    push(&mut rows, unit_row("fenestration.sill-height", say(locale, "Sill height", "Brüstungshöhe"), Dimension::Length, window.sill_height_m, 0.05, action, "sillHeightM", &id, system))?;
    push(&mut rows, unit_row("fenestration.frame", say(locale, "Frame conductance", "Rahmenleitwert"), Dimension::Conductance, window.frame_conductance_w_k, 0.1, action, "frameConductanceWK", &id, system))?;
    push(&mut rows, unit_row("fenestration.divider", say(locale, "Divider conductance", "Sprossenleitwert"), Dimension::Conductance, window.divider_conductance_w_k, 0.1, action, "dividerConductanceWK", &id, system))?;
    push(&mut rows, unit_row("fenestration.overhang-depth", say(locale, "Overhang depth", "Auskragung Tiefe"), Dimension::Length, window.overhang_depth_m, 0.05, action, "overhangDepthM", &id, system))?;
    push(&mut rows, unit_row("fenestration.overhang-offset", say(locale, "Overhang offset", "Auskragung Abstand"), Dimension::Length, window.overhang_offset_m, 0.05, action, "overhangOffsetM", &id, system))?;
    push(&mut rows, unit_row("fenestration.fin-depth", say(locale, "Fin depth", "Seitenblende Tiefe"), Dimension::Length, window.fin_depth_m, 0.05, action, "finDepthM", &id, system))?;
    push(&mut rows, unit_row("fenestration.fin-offset", say(locale, "Fin offset", "Seitenblende Abstand"), Dimension::Length, window.fin_offset_m, 0.05, action, "finOffsetM", &id, system))?;
    let glazing = window.glazing_construction_id.map(energy_target_id).unwrap_or_default();
    push(&mut rows, reference_row(windows, "fenestration.glazing", say(locale, "Glazing construction", "Verglasungsaufbau"), &glazing, glazing_construction_options(model, locale), action, "glazingConstruction", &id))?;
    Ok(rows)
}

fn zone_rows(zone: &Zone, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(zone.id);
    let action = SET_ZONE_PROPERTY_ACTION_ID;
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("zone.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("zone.name", say(locale, "Name", "Bezeichnung"), &zone.name, action, "name", &id))?;
    push(&mut rows, unit_row("zone.volume", say(locale, "Volume", "Volumen"), Dimension::Volume, zone.volume_m3, 1.0, action, "volumeM3", &id, system))?;
    push(&mut rows, number_row("zone.multiplier", say(locale, "Multiplier", "Multiplikator"), f64::from(zone.multiplier), 1.0, action, "multiplier", &id))?;
    push(&mut rows, toggle_row("zone.conditioned", say(locale, "Conditioned", "Konditioniert"), zone.conditioned, action, "conditioned", &id))?;
    push(&mut rows, toggle_row("zone.floor-area", say(locale, "Part of floor area", "Teil der Nettofläche"), zone.part_of_total_floor_area, action, "partOfTotalFloorArea", &id))?;
    Ok(rows)
}

/// 📛️ A material's WHOLE addressable record: its name, its roughness class and its seven SI scalars.
/// `set-material-property` now carries TEXT, and `change-material-roughness` is a real mutation kind,
/// so nothing here is read-only any more.
/// 🪑️ Space records retain their own identity while their thermal zone assignment remains editable.
fn space_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, space: &Space, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut rows = UiFixedList::default();
    let id = energy_target_id(space.id);
    push(&mut rows, read_only_row("space.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("space.name", say(locale, "Name", "Bezeichnung"), &space.name, SET_SPACE_PROPERTY_ACTION_ID, "name", &id))?;
    let zones = zone_options(model);
    push(&mut rows, reference_row(windows, "space.zone", say(locale, "Thermal zone", "Thermische Zone"), &energy_target_id(space.zone_id), zones, SET_SPACE_PROPERTY_ACTION_ID, "zone", &id))?;
    push(&mut rows, unit_row("space.floor-area", say(locale, "Floor area", "Grundfläche"), Dimension::Area, space.floor_area_m2, 0.1, SET_SPACE_PROPERTY_ACTION_ID, "floorAreaM2", &id, system))?;
    Ok(rows)
}

/// 🔌️ Every load family shares admitted zone and schedule reference controls.
fn load_reference_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, id: &str, zone: crate::model::EntityId, schedule: u32, locale: Locale) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("load.id", say(locale, "Id", "Id"), id))?;
    let zones = zone_options(model);
    push(&mut rows, reference_row(windows, "load.zone", say(locale, "Thermal zone", "Thermische Zone"), &energy_target_id(zone), zones, SET_LOAD_PROPERTY_ACTION_ID, "zone", id))?;
    push(&mut rows, reference_row(windows, "load.schedule", say(locale, "Schedule", "Profil"), &schedule.to_string(), schedule_options(model), SET_LOAD_PROPERTY_ACTION_ID, "schedule", id))?;
    Ok(rows)
}

/// 💨️ Loads and infiltration expose their own complete native scalar records.
/// 🌬️ A foldable design-flow preview derived from the same outdoor surface basis as simulation.
fn infiltration_design_group(model: &EnergyRowsView<'_>, target: &crate::model::Infiltration, locale: Locale, system: UnitSystem) -> UiAssemblyResult<Option<BuiltNode>> {
    use crate::air_exchange::{InfiltrationAreas, InfiltrationMethod};
    use crate::model::{OutsideBoundary, SurfaceClass};
    if !matches!(target.method, InfiltrationMethod::PerExteriorArea | InfiltrationMethod::PerExteriorWallArea) {
        return Ok(None);
    }
    let Some(zone) = model.zones.native().find(|zone| zone.id == target.zone_id) else { return Ok(None) };
    let mut areas = InfiltrationAreas::default();
    for surface in model.surfaces.native().filter(|surface| surface.zone_id == target.zone_id) {
        if *surface.outside_boundary_condition.get() != OutsideBoundary::OutdoorAir {
            continue;
        }
        let gross = crate::geometry::planar_surface_area_m2(surface.vertices_m.get());
        areas.exterior_m2 += gross;
        if *surface.class.get() == SurfaceClass::ExteriorWall {
            areas.exterior_wall_m2 += gross;
        }
    }
    let area = areas.for_method(target.method);
    let flow_m3_h = target.flow_per_exterior_area_m3_s_m2 * area * 3600.0;
    let title = ui_label(say(locale, "Design infiltration", "Auslegungsinfiltration"))?;
    let mut group = ui_id(ui::tree_item(title).default_open(true), format!("{ROOT}.infiltration.design"))?;
    let mut rows = UiFixedList::default();
    let area_label = if target.method == InfiltrationMethod::PerExteriorWallArea {
        say(locale, "Gross exterior wall area", "Brutto-Außenwandfläche")
    } else {
        say(locale, "Gross exterior area", "Brutto-Außenfläche")
    };
    for (field, label, dimension, value) in [
        ("area", area_label, Dimension::Area, area),
        ("flow", say(locale, "Design flow", "Auslegungsvolumenstrom"), Dimension::AirFlowHourly, flow_m3_h),
    ] {
        push(&mut rows, read_only_row(&format!("infiltration.design.{field}"), &units::caption(label, dimension, system), system.shown(dimension, &value.to_string())))?;
    }
    if zone.volume_m3.is_finite() && zone.volume_m3 > 0.0 {
        push(&mut rows, read_only_row("infiltration.design.ach", say(locale, "Air changes per hour", "Luftwechsel pro Stunde"), (flow_m3_h / zone.volume_m3 * 1e6).round() / 1e6))?;
    }
    push(&mut rows, read_only_row("infiltration.design.note", say(locale, "Basis", "Grundlage"), say(locale, "From drawn surfaces at full schedule", "Aus gezeichneten Flächen bei vollem Zeitplan")))?;
    for row in rows {
        group = group.try_child(row).map_err(|_| ui_error("ui.node.child"))?;
    }
    ui_build(group).map(Some)
}

fn load_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, entity: crate::model::EntityId, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(entity);
    if let Some(target) = model.people.find(|row| row.id == entity) {
        let mut rows = load_reference_rows(windows, model, &id, target.zone_id, target.schedule_id.0, locale)?;
        push(&mut rows, reference_row(windows, "load.activity", say(locale, "Activity schedule", "Aktivitätsprofil"), &target.activity_schedule_id.0.to_string(), schedule_options(model), SET_LOAD_PROPERTY_ACTION_ID, "activitySchedule", &id))?;
        push(&mut rows, unit_row("load.peoplePerArea", say(locale, "People", "Personen"), Dimension::PeoplePerArea, target.people_per_area, 0.01, SET_LOAD_PROPERTY_ACTION_ID, "peoplePerArea", &id, system))?;
        for (field, en, de, value, fraction) in [
            ("sensibleFraction", "Sensible fraction", "Sensibler Anteil", target.sensible_fraction, true),
            ("latentFraction", "Latent fraction", "Latenter Anteil", target.latent_fraction, true),
            ("radiantFraction", "Radiant fraction", "Strahlungsanteil", target.radiant_fraction, true),
        ] {
            let suffix = format!("load.{field}");
            let label = say(locale, en, de);
            push(&mut rows, if fraction { slider_row(&suffix, label, value, (0.0, 1.0, 0.01), SET_LOAD_PROPERTY_ACTION_ID, field, &id) } else { number_row(&suffix, label, value, 0.01, SET_LOAD_PROPERTY_ACTION_ID, field, &id) })?;
        }
        return Ok(rows);
    }
    if let Some(target) = model.lighting.find(|row| row.id == entity) {
        let mut rows = load_reference_rows(windows, model, &id, target.zone_id, target.schedule_id.0, locale)?;
        push(&mut rows, unit_row("load.wattsPerArea", say(locale, "Power", "Leistung"), Dimension::ElectricPowerDensity, target.watts_per_area, 0.01, SET_LOAD_PROPERTY_ACTION_ID, "wattsPerArea", &id, system))?;
        for (field, en, de, value, fraction) in [
            ("radiantFraction", "Radiant fraction", "Strahlungsanteil", target.radiant_fraction, true),
            ("visibleFraction", "Visible fraction", "Sichtbarer Anteil", target.visible_fraction, true),
            ("returnAirFraction", "Return air fraction", "Abluftanteil", target.return_air_fraction, true),
        ] {
            let suffix = format!("load.{field}");
            let label = say(locale, en, de);
            push(&mut rows, if fraction { slider_row(&suffix, label, value, (0.0, 1.0, 0.01), SET_LOAD_PROPERTY_ACTION_ID, field, &id) } else { number_row(&suffix, label, value, 0.01, SET_LOAD_PROPERTY_ACTION_ID, field, &id) })?;
        }
        return Ok(rows);
    }
    if let Some(target) = model.equipment.find(|row| row.id == entity) {
        let mut rows = load_reference_rows(windows, model, &id, target.zone_id, target.schedule_id.0, locale)?;
        push(&mut rows, unit_row("load.wattsPerArea", say(locale, "Power", "Leistung"), Dimension::ElectricPowerDensity, target.watts_per_area, 0.01, SET_LOAD_PROPERTY_ACTION_ID, "wattsPerArea", &id, system))?;
        for (field, en, de, value, fraction) in [
            ("radiantFraction", "Radiant fraction", "Strahlungsanteil", target.radiant_fraction, true),
            ("latentFraction", "Latent fraction", "Latenter Anteil", target.latent_fraction, true),
        ] {
            let suffix = format!("load.{field}");
            let label = say(locale, en, de);
            push(&mut rows, if fraction { slider_row(&suffix, label, value, (0.0, 1.0, 0.01), SET_LOAD_PROPERTY_ACTION_ID, field, &id) } else { number_row(&suffix, label, value, 0.01, SET_LOAD_PROPERTY_ACTION_ID, field, &id) })?;
        }
        return Ok(rows);
    }
    if let Some(target) = model.infiltrations.find(|row| row.id == entity) {
        let mut rows = load_reference_rows(windows, model, &id, target.zone_id, target.schedule_id.0, locale)?;
        use crate::air_exchange::InfiltrationMethod;
        let method = match target.method { InfiltrationMethod::ScheduledAch => "scheduledAch", InfiltrationMethod::PerExteriorArea => "perExteriorArea", InfiltrationMethod::PerExteriorWallArea => "perExteriorWallArea", InfiltrationMethod::EffectiveLeakageArea => "effectiveLeakageArea", InfiltrationMethod::WindAndStack => "windAndStack" };
        let methods = [("scheduledAch", "Scheduled ACH", "Geplanter Luftwechsel"), ("perExteriorArea", "Per exterior area", "Je Außenfläche"), ("perExteriorWallArea", "Per exterior wall area", "Je Außenwandfläche"), ("effectiveLeakageArea", "Effective leakage area", "Effektive Leckagefläche"), ("windAndStack", "Wind and stack", "Wind und Auftrieb")].into_iter().map(|(id, en, de)| (id.to_string(), say(locale, en, de).to_string())).collect();
        push(&mut rows, select_row("load.method", say(locale, "Method", "Methode"), method, methods, SET_LOAD_PROPERTY_ACTION_ID, "method", &id))?;
        let stack = matches!(target.method, InfiltrationMethod::WindAndStack);
        let coefficient = |dimension: Dimension| stack.then_some(dimension);
        let kept = |en: &'static str, de: &'static str| if stack { say(locale, en, de).to_string() } else { format!("{} (SI)", say(locale, en, de)) };
        for (field, label, value, dimension, fraction) in [
            ("designFlowAch", say(locale, "Air changes per hour", "Luftwechsel pro Stunde").to_string(), target.design_flow_ach, None, false),
            ("flowPerExteriorAreaM3SM2", say(locale, "Flow per exterior area", "Volumenstrom je Außenfläche").to_string(), target.flow_per_exterior_area_m3_s_m2, Some(Dimension::FlowPerArea), false),
            ("effectiveLeakageAreaM2", say(locale, "Leakage area", "Leckagefläche").to_string(), target.effective_leakage_area_m2, Some(Dimension::LeakageArea), false),
            ("dischargeCoefficient", say(locale, "Discharge coefficient", "Ausflusskoeffizient").to_string(), target.discharge_coefficient, None, true),
            ("stackHeightM", say(locale, "Stack height", "Auftriebshöhe").to_string(), target.stack_height_m, Some(Dimension::Length), false),
            ("constantTermCoefficient", kept("Constant coefficient", "Konstanter Koeffizient"), target.constant_term_coefficient, coefficient(Dimension::AirFlow), false),
            ("temperatureTermCoefficient", kept("Temperature coefficient", "Temperaturkoeffizient"), target.temperature_term_coefficient, coefficient(Dimension::PerTemperature), false),
            ("velocityTermCoefficient", kept("Velocity coefficient", "Geschwindigkeitskoeffizient"), target.velocity_term_coefficient, coefficient(Dimension::PerSpeed), false),
            ("velocitySquaredTermCoefficient", kept("Velocity squared coefficient", "Quadratischer Geschwindigkeitskoeffizient"), target.velocity_squared_term_coefficient, coefficient(Dimension::PerSpeedSquared), false),
        ] {
            let suffix = format!("load.{field}");
            let row = match dimension {
                Some(dimension) => unit_row(&suffix, &label, dimension, value, 0.01, SET_LOAD_PROPERTY_ACTION_ID, field, &id, system),
                None if fraction => slider_row(&suffix, &label, value, (0.0, 1.0, 0.01), SET_LOAD_PROPERTY_ACTION_ID, field, &id),
                None => number_row(&suffix, &label, value, 0.01, SET_LOAD_PROPERTY_ACTION_ID, field, &id),
            };
            push(&mut rows, row)?;
        }
        if let Some(group) = infiltration_design_group(model, &target, locale, system)? {
            push(&mut rows, Ok(group))?;
        }
        return Ok(rows);
    }
    Err(ui_error("ui.document"))
}

/// 🌡️ Ideal loads include supply air temperatures, outdoor air and optional capacity limits.
fn hvac_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, entity: crate::model::EntityId, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let target = model.ideal_loads.find(|row| row.id == entity).ok_or_else(|| ui_error("ui.document"))?;
    let mut rows = UiFixedList::default();
    let id = energy_target_id(entity);
    let zones = zone_options(model);
    push(&mut rows, read_only_row("hvac.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, reference_row(windows, "hvac.zone", say(locale, "Thermal zone", "Thermische Zone"), &energy_target_id(target.zone_id), zones, SET_HVAC_PROPERTY_ACTION_ID, "zone", &id))?;
    for (field, en, de, value, step, dimension) in [
        ("maxHeatingSupplyAirTempC", "Heating supply temperature", "Heiz-Zulufttemperatur", target.max_heating_supply_air_temp_c, 0.1, Dimension::Temperature),
        ("minCoolingSupplyAirTempC", "Cooling supply temperature", "Kühl-Zulufttemperatur", target.min_cooling_supply_air_temp_c, 0.1, Dimension::Temperature),
        ("outdoorAirPerPersonM3S", "Outdoor air per person", "Außenluft je Person", target.outdoor_air_per_person_m3_s, 0.001, Dimension::AirFlow),
        ("outdoorAirPerAreaM3SM2", "Outdoor air per area", "Außenluft je Fläche", target.outdoor_air_per_area_m3_s_m2, 0.0001, Dimension::FlowPerArea),
    ] {
        push(&mut rows, unit_row(&format!("hvac.{field}"), say(locale, en, de), dimension, value, step, SET_HVAC_PROPERTY_ACTION_ID, field, &id, system))?;
    }
    for (field, en, de, capacity) in [
        ("maxHeatingCapacityW", "Heating capacity, empty = unlimited", "Heizleistung, leer = unbegrenzt", target.max_heating_capacity_w),
        ("maxCoolingCapacityW", "Cooling capacity, empty = unlimited", "Kühlleistung, leer = unbegrenzt", target.max_cooling_capacity_w),
    ] {
        push(&mut rows, units::text_row(&format!("hvac.{field}"), say(locale, en, de), Dimension::Capacity, &capacity.map(|value| value.to_string()).unwrap_or_default(), units::Target { system, action: SET_HVAC_PROPERTY_ACTION_ID, field, id: Some(&id) }))?;
    }
    Ok(rows)
}

fn material_rows(material: &Material, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(material.id);
    let action = SET_MATERIAL_PROPERTY_ACTION_ID;
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("material.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("material.name", say(locale, "Name", "Bezeichnung"), &material.name, action, "name", &id))?;
    push(&mut rows, select_row("material.roughness", say(locale, "Roughness", "Rauigkeit"), surface_roughness_id(material.roughness), roughness_options(locale), action, "roughness", &id))?;
    push(&mut rows, unit_row("material.thickness", say(locale, "Thickness", "Dicke"), Dimension::Thickness, material.thickness_m, 0.01, action, "thicknessM", &id, system))?;
    push(&mut rows, unit_row("material.conductivity", say(locale, "Conductivity", "Leitfähigkeit"), Dimension::Conductivity, material.conductivity_w_m_k, 0.01, action, "conductivityWMK", &id, system))?;
    push(&mut rows, unit_row("material.density", say(locale, "Density", "Rohdichte"), Dimension::Density, material.density_kg_m3, 10.0, action, "densityKgM3", &id, system))?;
    push(&mut rows, unit_row("material.specific-heat", say(locale, "Specific heat", "Wärmekapazität"), Dimension::SpecificHeat, material.specific_heat_j_kg_k, 10.0, action, "specificHeatJKgK", &id, system))?;
    push(&mut rows, slider_row("material.thermal-absorptance", say(locale, "Thermal absorptance", "Emissionsgrad"), material.thermal_absorptance, (0.0, 1.0, 0.01), action, "thermalAbsorptance", &id))?;
    push(&mut rows, slider_row("material.solar-absorptance", say(locale, "Solar absorptance", "Solarer Absorptionsgrad"), material.solar_absorptance, (0.0, 1.0, 0.01), action, "solarAbsorptance", &id))?;
    push(&mut rows, slider_row("material.visible-absorptance", say(locale, "Visible absorptance", "Visueller Absorptionsgrad"), material.visible_absorptance, (0.0, 1.0, 0.01), action, "visibleAbsorptance", &id))?;
    Ok(rows)
}

/// 🌾️ Glazing material. The six fields `change-glazing-material-*`/`rename-glazing-material` name
/// are editable; the four reflectances and the infrared transmittance have NO mutation kind, so they
/// are reported read-only rather than offered as a control that would refuse on change.
fn glazing_material_rows(material: &GlazingMaterial, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(material.id);
    let action = SET_GLAZING_MATERIAL_PROPERTY_ACTION_ID;
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("glazing.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("glazing.name", say(locale, "Name", "Bezeichnung"), &material.name, action, "name", &id))?;
    push(&mut rows, unit_row("glazing.thickness", say(locale, "Thickness", "Dicke"), Dimension::Thickness, material.thickness_m, 0.001, action, "thicknessM", &id, system))?;
    push(&mut rows, unit_row("glazing.conductivity", say(locale, "Conductivity", "Leitfähigkeit"), Dimension::Conductivity, material.conductivity_w_m_k, 0.01, action, "conductivityWMK", &id, system))?;
    push(&mut rows, slider_row("glazing.solar-transmittance", say(locale, "Solar transmittance", "Solare Transmission"), material.solar_transmittance, (0.0, 1.0, 0.01), action, "solarTransmittance", &id))?;
    push(&mut rows, slider_row("glazing.visible-transmittance", say(locale, "Visible transmittance", "Lichttransmission"), material.visible_transmittance, (0.0, 1.0, 0.01), action, "visibleTransmittance", &id))?;
    push(&mut rows, slider_row("glazing.emissivity-front", say(locale, "Emissivity front", "Emissionsgrad außen"), material.infrared_emissivity_front, (0.0, 1.0, 0.01), action, "infraredEmissivityFront", &id))?;
    push(&mut rows, slider_row("glazing.emissivity-back", say(locale, "Emissivity back", "Emissionsgrad innen"), material.infrared_emissivity_back, (0.0, 1.0, 0.01), action, "infraredEmissivityBack", &id))?;
    push(&mut rows, read_only_row("glazing.solar-reflectance", say(locale, "Solar reflectance (front/back)", "Solare Reflexion (außen/innen)"), format!("{} / {}", material.solar_reflectance_front, material.solar_reflectance_back)))?;
    push(&mut rows, read_only_row("glazing.infrared-transmittance", say(locale, "Infrared transmittance", "Infrarot-Transmission"), material.infrared_transmittance))?;
    Ok(rows)
}

/// 🪣️ Gas gap: thickness, fill gas and name — the record's whole addressable surface.
fn gas_material_rows(material: &GasMaterial, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(material.id);
    let action = SET_GAS_MATERIAL_PROPERTY_ACTION_ID;
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("gas.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("gas.name", say(locale, "Name", "Bezeichnung"), &material.name, action, "name", &id))?;
    push(&mut rows, unit_row("gas.thickness", say(locale, "Thickness", "Dicke"), Dimension::Thickness, material.thickness_m, 0.001, action, "thicknessM", &id, system))?;
    push(&mut rows, select_row("gas.kind", say(locale, "Gas", "Gas"), gas_kind_id(material.gas), gas_options(locale), action, "gas", &id))?;
    Ok(rows)
}

/// 👆️ A construction: its name, the `select` that APPENDS a layer and the U-value the stack implies.
/// The stack itself is the windowed [`construction_layers_section`] beside this one, because a stack
/// is a list of unbounded length and this section is a fixed form.
fn construction_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, construction: &Construction, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let id = energy_target_id(construction.id);
    let action = SET_CONSTRUCTION_PROPERTY_ACTION_ID;
    let options = layer_options(model, locale);
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("construction.id", say(locale, "Id", "Id"), &id))?;
    push(&mut rows, text_row("construction.name", say(locale, "Name", "Bezeichnung"), &construction.name, action, "name", &id))?;
    if !options.is_empty() {
        push(&mut rows, reference_row(windows, "construction.add-layer", say(locale, "Add layer", "Schicht hinzufügen"), "", options, action, "addLayer", &id))?;
    }
    push(&mut rows, read_only_row("construction.u-value", &units::caption(say(locale, "U-value", "U-Wert"), Dimension::Transmittance, system), construction_u_value_text(model, construction, locale, system)))?;
    Ok(rows)
}

/// ➖️ One row of a construction's layer stack: the layer's own catalogue `select`, or its remove
/// verb. Two rows per layer over ONE flat list, so the section stamps the stack's whole extent and
/// the host streams the slice it shows — a 40-layer construction is scrollable, not a "+N" count.
enum LayerRow {
    Pick { index: usize, material: String },
    Remove { index: usize },
}

fn layer_rows(construction: &Construction) -> Vec<LayerRow> {
    construction.layer_material_ids.iter().enumerate().flat_map(|(index, layer)| [LayerRow::Pick { index, material: energy_target_id(*layer) }, LayerRow::Remove { index }]).collect()
}

/// 🥞️ The EDITABLE layer stack as its own windowed section. Each layer costs TWO argument maps (the
/// `replaceLayer:<index>` select and the `removeLayer` button) — the arena budget this panel shares
/// with the tree (`📓️UiValue Map Ascending Keys & One-Page Arena`) is why the move-up/move-down verbs
/// of `set-construction-property` stay reachable from the palette rather than as two more buttons.
fn construction_layers_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, construction: &Construction, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let id = energy_target_id(construction.id);
    let options = layer_options(model, locale);
    let rows = layer_rows(construction);
    let label = ui_label(format!("{} ({})", say(locale, "Layers", "Schichten"), construction.layer_material_ids.len()))?;
    builder.window_section_or_placeholder(
        windows,
        &format!("{ROOT}.construction.layers"),
        Some(label),
        true,
        &rows,
        |row| match row {
            LayerRow::Pick { index, material } => reference_row(
                windows,
                &format!("construction.layer.{index}"),
                &format!("{} {}", say(locale, "Layer", "Schicht"), index + 1),
                material,
                options.clone(),
                SET_CONSTRUCTION_PROPERTY_ACTION_ID,
                &format!("replaceLayer:{index}"),
                &id,
            ),
            LayerRow::Remove { index } => layer_button(&format!("construction.layer.{index}.remove"), say(locale, "Remove layer", "Schicht entfernen"), &id, "removeLayer", *index),
        },
        ui_label(say(locale, "None", "Keine"))?,
    )
}

/// 🧩️ One layer verb that carries its own operand: an `Activate` button merges NO value, so the index
/// travels in the authored map beside the property.
fn layer_button(row_id_suffix: &str, label: &str, id: &str, property: &str, index: usize) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{row_id_suffix}");
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    args.push("construction".into(), ui_value_text(id)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    args.push("property".into(), ui_value_text(property)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    args.push("value".into(), ui_value_text(index.to_string())?).map_err(|_| ui_error("ui.value.map.entry"))?;
    action_button(&format!("{row_id}.button"), label, energy_model_action(SET_CONSTRUCTION_PROPERTY_ACTION_ID, Some(UiValue::Map(args.finish())))?)
}

/// 🔥️ Σ R of the stack plus the two standard films, inverted — the engine's OWN
/// `material::construction_u_value`, never a second formula. A stack that names a pane or a gas gap
/// has no `Material` row for that layer, and this helper takes opaque layers only, so such a
/// construction reports honestly that its U-value is not derivable here instead of printing a number
/// computed from the layers it happened to resolve.
fn construction_u_value_text(model: &EnergyRowsView<'_>, construction: &Construction, locale: Locale, system: UnitSystem) -> String {
    let mut layers: Vec<Material> = Vec::with_capacity(construction.layer_material_ids.len());
    for layer in &construction.layer_material_ids {
        let Some(material) = model.materials.find(|material| material.id == *layer) else {
            return say(locale, "— (non-opaque layer)", "— (nicht-opake Schicht)").to_string();
        };
        layers.push(material.clone());
    }
    if layers.is_empty() {
        return say(locale, "—", "—").to_string();
    }
    let u = crate::material::construction_u_value(&layers, crate::material::R_FILM_INTERIOR_M2K_W, crate::material::R_FILM_EXTERIOR_M2K_W);
    format!("{:.3}", system.convert(Dimension::Transmittance, u))
}

/// 🌀️ A thermostat's four fields, all carried by ONE `set-thermostat-setpoints` payload — so each
/// control has to restate the other three, which `patch_args` cannot express. They are therefore
/// bound with the full payload map instead of the flat `{field, id}` one.
fn thermostat_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, thermostat: &Thermostat, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("thermostat.id", say(locale, "Id", "Id"), energy_target_id(thermostat.id)))?;
    let zones = zone_options(model);
    push(&mut rows, thermostat_select(windows, "thermostat.zone", say(locale, "Thermal zone", "Thermische Zone"), thermostat, "zone", &energy_target_id(thermostat.zone_id), zones))?;
    let options = schedule_options(model);
    push(
        &mut rows,
        thermostat_select(windows, "thermostat.heating-schedule", say(locale, "Heating setpoint schedule", "Heiz-Sollwertprofil"), thermostat, "heatingSchedule", &thermostat.heating_setpoint_schedule_id.0.to_string(), options.clone()),
    )?;
    push(
        &mut rows,
        thermostat_select(windows, "thermostat.cooling-schedule", say(locale, "Cooling setpoint schedule", "Kühl-Sollwertprofil"), thermostat, "coolingSchedule", &thermostat.cooling_setpoint_schedule_id.0.to_string(), options),
    )?;
    push(&mut rows, thermostat_number("thermostat.heating-throttle", &units::caption(say(locale, "Heating throttle range", "Heiz-Regelbereich"), Dimension::TemperatureDifference, system), thermostat, "heatingThrottleRangeK", thermostat.heating_throttle_range_k, system))?;
    push(&mut rows, thermostat_number("thermostat.cooling-throttle", &units::caption(say(locale, "Cooling throttle range", "Kühl-Regelbereich"), Dimension::TemperatureDifference, system), thermostat, "coolingThrottleRangeK", thermostat.cooling_throttle_range_k, system))?;
    Ok(rows)
}

/// 🌁️ The WHOLE `set-thermostat-setpoints` payload at its current values, PLUS `field` naming the one
/// slot this control edits. The host merges the typed scalar under `value`, and the bridge copies it
/// into the named slot.
///
/// ⚠️ The earlier shape DROPPED the edited key and relied on the bridge reading `value` — which that
/// action's arm never did, so every setpoint edit silently wrote the arm's own default (2.0 K, or
/// schedule 0). Authoring every key means that even a lost `field` marker degrades to a no-op rather
/// than to a wrong number. `UiMapBuilder` admits ascending keys only, hence the order below.
fn thermostat_args(thermostat: &Thermostat, edited: &str, picked: Option<&str>, unit: Option<&str>) -> UiAssemblyResult<UiValue> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    let entries: Vec<(&str, String)> = vec![
        ("coolingSchedule", thermostat.cooling_setpoint_schedule_id.0.to_string()),
        ("coolingThrottleRangeK", thermostat.cooling_throttle_range_k.to_string()),
        ("field", edited.to_string()),
        ("heatingSchedule", thermostat.heating_setpoint_schedule_id.0.to_string()),
        ("heatingThrottleRangeK", thermostat.heating_throttle_range_k.to_string()),
        ("thermostat", thermostat.id.0.to_string()),
    ];
    let tail = unit.map(|unit| ("unit", unit.to_string())).into_iter().chain(picked.map(|value| ("value", value.to_string()))).chain([("zone", thermostat.zone_id.0.to_string())]);
    for (key, value) in entries.into_iter().chain(tail) {
        args.push(key.to_owned(), ui_value_text(value)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    }
    Ok(UiValue::Map(args.finish()))
}

fn thermostat_select(windows: &TreeWindows<'_>, suffix: &str, label: &str, thermostat: &Thermostat, field: &str, value: &str, options: Vec<(String, String)>) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    if options.len() > REFERENCE_SELECT_ITEMS_MAX {
        return reference_picker_item(windows, &row_id, ui_label(label)?, value, &options, |option| energy_model_action(SET_THERMOSTAT_SETPOINTS_ACTION_ID, Some(thermostat_args(thermostat, field, Some(option), None)?)));
    }
    let mut control = ui_id(ui::select(ui_text(value)?), format!("{row_id}.select"))?;
    for (option, option_label) in options {
        control = control.try_item(ui_text(option)?, ui_label(option_label)?).map_err(|_| ui_error("ui.select.item"))?;
    }
    control_row(&row_id, label, ui_build(bind_full(control, thermostat, field, None)?)?)
}

fn thermostat_number(suffix: &str, label: &str, thermostat: &Thermostat, field: &str, value: f64, system: UnitSystem) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let dimension = Dimension::TemperatureDifference;
    let control = ui_id(ui::input(InputKind::Number).value(ui_text(system.shown(dimension, &value.to_string()))?).step(system.step(dimension, 0.1)), format!("{row_id}.input"))?;
    control_row(&row_id, label, ui_build(bind_full(control, thermostat, field, (system == UnitSystem::Ip).then_some(dimension.unit().id))?)?)
}

fn bind_full<B: HasBase>(builder: B, thermostat: &Thermostat, field: &str, unit: Option<&str>) -> UiAssemblyResult<B> {
    let (action, args) = energy_model_action(SET_THERMOSTAT_SETPOINTS_ACTION_ID, Some(thermostat_args(thermostat, field, None, unit)?))?;
    match args {
        Some(args) => builder.try_on_with(Trigger::Change, action, args).map_err(|_| ui_error("ui.control.binding")),
        None => builder.try_on(Trigger::Change, action).map_err(|_| ui_error("ui.control.binding")),
    }
}

/// 📍️ The site's five scalars, each a continuous control that presses exactly its own `change-site-<field>` leaf.
fn site_rows(model: &EnergyRowsView<'_>, locale: Locale, system: UnitSystem) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let site = &model.site;
    let mut rows = UiFixedList::default();
    push(&mut rows, site_number("site.latitude", say(locale, "Latitude (°)", "Breitengrad (°)"), "latitudeDeg", site.latitude_deg))?;
    push(&mut rows, site_number("site.longitude", say(locale, "Longitude (°)", "Längengrad (°)"), "longitudeDeg", site.longitude_deg))?;
    push(&mut rows, unit_site_elevation(say(locale, "Elevation", "Höhe"), site.elevation_m, system))?;
    push(&mut rows, site_number("site.time-zone", say(locale, "Time zone (h)", "Zeitzone (h)"), "timeZoneHours", site.time_zone_hours))?;
    push(&mut rows, site_number("site.north-axis", say(locale, "North axis (°)", "Nordachse (°)"), "northAxisDeg", site.north_axis_deg))?;
    Ok(rows)
}

/// 🛂️ A site control authors only the `field` marker the bridge routes the host-merged `value` to: one press sets one
/// field (`change-site-<field>`), and the other site fields are never re-sent from a render that may be stale.
fn site_args(edited: &str) -> UiAssemblyResult<UiValue> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    args.push("field".to_owned(), ui_value_text(edited.to_string())?).map_err(|_| ui_error("ui.value.map.entry"))?;
    Ok(UiValue::Map(args.finish()))
}

/// ⛰️ The site elevation, shown and typed in `system`; in IP the argument map names the unit and the SI value it holds.
fn unit_site_elevation(name: &str, value: f64, system: UnitSystem) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.site.elevation");
    let dimension = Dimension::Length;
    let held = value.to_string();
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    let ip = system == UnitSystem::Ip;
    for (key, entry) in [("field", Some("elevationM")), ("held", ip.then_some(held.as_str())), ("unit", ip.then_some(dimension.unit().id))] {
        if let Some(entry) = entry {
            args.push(key.to_owned(), ui_value_text(entry)?).map_err(|_| ui_error("ui.value.map.entry"))?;
        }
    }
    let control = ui_id(ui::input(InputKind::Number).value(ui_text(system.shown(dimension, &held))?).step(system.step(dimension, 0.1)), format!("{row_id}.input"))?;
    let (action, args) = energy_model_action(SET_SITE_ACTION_ID, Some(UiValue::Map(args.finish())))?;
    let control = match args {
        Some(args) => control.try_on_with(Trigger::Change, action, args).map_err(|_| ui_error("ui.control.binding"))?,
        None => control.try_on(Trigger::Change, action).map_err(|_| ui_error("ui.control.binding"))?,
    };
    control_row(&row_id, &units::caption(name, dimension, system), ui_build(control)?)
}

fn site_number(suffix: &str, label: &str, field: &str, value: f64) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let control = ui_id(ui::input(InputKind::Number).value(ui_text(format!("{value}"))?).step(0.1), format!("{row_id}.input"))?;
    let (action, args) = energy_model_action(SET_SITE_ACTION_ID, Some(site_args(field)?))?;
    let control = match args {
        Some(args) => control.try_on_with(Trigger::Change, action, args).map_err(|_| ui_error("ui.control.binding"))?,
        None => control.try_on(Trigger::Change, action).map_err(|_| ui_error("ui.control.binding"))?,
    };
    control_row(&row_id, label, ui_build(control)?)
}

fn shading_rows(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, shading: &ShadingSurface, locale: Locale) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("shading.id", say(locale, "Id", "Id"), energy_target_id(shading.id)))?;
    let id = energy_target_id(shading.id);
    push(&mut rows, text_row("shading.name", say(locale, "Name", "Bezeichnung"), &shading.name, SET_SHADING_PROPERTY_ACTION_ID, "name", &id))?;
    let mut options = vec![(String::new(), say(locale, "Opaque", "Undurchlässig").to_string())];
    options.extend(schedule_options(model));
    let schedule = shading.transmittance_schedule_id.map(|id| id.0.to_string()).unwrap_or_default();
    push(&mut rows, reference_row(windows, "shading.transmittance", say(locale, "Transmittance schedule", "Transmissionsprofil"), &schedule, options, SET_SHADING_PROPERTY_ACTION_ID, "transmittanceSchedule", &id))?;
    push(&mut rows, read_only_row("shading.vertices", say(locale, "Vertices", "Eckpunkte"), shading.vertices_m.len()))?;
    Ok(rows)
}
//#endregion 🔖️Sections

/// 🎨️ The result-field selector: which published per-surface quantity the 3d window colours by.
///
/// 🎛️ It authors NO arguments at all. `set-result-field`'s bridge arm prefers a named `field` over the
/// host-merged `value`, so authoring `{field: <current>}` would pin the select to the value it already
/// has and every pick would be a no-op; an empty descriptor lets the host's `{value}` merge be the
/// only source. The verb is declared APP-level
/// (`semio_s_artifact_energy_model_editor_edit::window_shared_action_definitions`), so this control dispatches whichever
/// window is active — the panel is docked beside all four.
fn results_rows(config: &EnergyModelConfig, locale: Locale) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let current = result_field(config);
    let row_id = format!("{ROOT}.results.field");
    let mut control = ui_id(ui::select(ui_text(current.id())?), format!("{row_id}.select"))?;
    for field in ResultField::ALL {
        let label = match field {
            ResultField::ConductionLoss => say(locale, "Conduction loss", "Transmissionsverlust"),
            ResultField::ConductionGain => say(locale, "Conduction gain", "Transmissionsgewinn"),
            ResultField::SolarTransmitted => say(locale, "Solar transmitted", "Solare Transmission"),
            ResultField::SolarAbsorbed => say(locale, "Solar absorbed", "Solare Absorption"),
        };
        control = control.try_item(ui_text(field.id())?, ui_label(label)?).map_err(|_| ui_error("ui.select.item"))?;
    }
    let (action, _) = energy_model_action(SET_RESULT_FIELD_ACTION_ID, None)?;
    let control = control.try_on(Trigger::Change, action).map_err(|_| ui_error("ui.control.binding"))?;
    let mut rows = UiFixedList::default();
    push(&mut rows, control_row(&row_id, say(locale, "Surfaces coloured by", "Flächen eingefärbt nach"), ui_build(control)?))?;
    units::system_rows(&mut rows, unit_system(config), locale)?;
    Ok(rows)
}

/// 🧍️ The Results section every body carries — the document summary AND every entity form's footer,
/// so the colour field is one click away whatever is selected.
fn results_section(builder: PanelTreeBuilder, config: &EnergyModelConfig, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    builder.section(format!("{ROOT}.results"), Some(ui_label(say(locale, "Results and units", "Ergebnisse und Einheiten"))?), true, results_rows(config, locale)?)?.build()
}

//#region 🔖️Render
fn summary(model: &EnergyRowsView<'_>, snapshot: &EnergyModelSnapshot, config: &EnergyModelConfig, key: Option<&RevisionKey>, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let view = snapshot.model.read();
    let mut counts = UiFixedList::default();
    push(&mut counts, read_only_row("summary.name", say(locale, "Model", "Modell"), &model.name))?;
    for (suffix, label, count) in [
        ("summary.zones", say(locale, "Zones", "Zonen"), model.zones.len()),
        ("summary.surfaces", say(locale, "Surfaces", "Flächen"), model.surfaces.len()),
        ("summary.fenestrations", say(locale, "Windows", "Fenster"), model.fenestrations.len()),
        ("summary.shading", say(locale, "Shading surfaces", "Verschattungsflächen"), model.shading_surfaces.len()),
        ("summary.materials", say(locale, "Materials", "Materialien"), model.materials.len()),
        ("summary.constructions", say(locale, "Constructions", "Konstruktionen"), model.constructions.len()),
        ("summary.thermostats", say(locale, "Thermostats", "Thermostate"), model.thermostats.len()),
    ] {
        push(&mut counts, read_only_row(suffix, label, count))?;
    }
    let mut network = UiFixedList::default();
    push(&mut network, toggle_row("airflow.present", say(locale, "Airflow network", "Luftströmungsnetz"), view.airflow_network.is_some(), crate::editor_commands::SET_ENTITY_FIELD_ACTION_ID, "present", crate::editor_interaction::catalogue::NETWORK_TARGET))?;
    if let Some(note) = crate::editor_interaction::catalogue::family_note("airflow_network", locale) {
        push(&mut network, read_only_row("airflow.note", say(locale, "Simulation", "Simulation"), note))?;
    }
    let builder = PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.summary"), Some(ui_label(say(locale, "Document", "Dokument"))?), true, counts)?;
    let builder = entities::problems_section(builder, windows, &view, key, locale)?;
    let builder = builder.section(format!("{ROOT}.site"), Some(ui_label(say(locale, "Site", "Standort"))?), true, site_rows(model, locale, unit_system(config))?)?;
    let builder = entities::add_section(builder, windows, locale)?;
    let builder = entities::library_section(builder, windows, None, locale)?;
    let builder = entities::ground_section(builder, windows, &view, locale, unit_system(config))?;
    let builder = builder.section(format!("{ROOT}.airflow"), Some(ui_label(say(locale, "Airflow", "Luftströmung"))?), false, network)?;
    let builder = crate::editor_edit::windows::results::findings::model_section(builder, windows, &format!("{ROOT}.findings"), snapshot, key, locale)?;
    results_section(builder, config, locale)
}

/// 🗂️ The panel body: the first resolvable selected entity's editable fields, or the document +
/// site summary. Every group title is the entity's own noun, so the panel reads as "Window" /
/// "Construction" rather than as a generic "Properties".
pub fn render(snapshot: &EnergyModelSnapshot, interaction: &EnergyModelInteractionSnapshot, config: &EnergyModelConfig, key: Option<&RevisionKey>, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let latch = crate::snapshot::state::ProjectionFault::default();
    let view = snapshot.model.read();
    let rows = view.rows(&latch);
    let tree = render_rows(&rows, snapshot, interaction, config, key, locale, windows);
    latch.finish().map_err(|_| ui_error("ui.document"))?;
    tree
}

enum InspectedTarget<'a> {
    Door(crate::model::Door),
    Entity(&'a str, &'static crate::editor_interaction::catalogue::Family, usize),
}

fn render_rows(model: &EnergyRowsView<'_>, snapshot: &EnergyModelSnapshot, interaction: &EnergyModelInteractionSnapshot, config: &EnergyModelConfig, key: Option<&RevisionKey>, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let view = snapshot.model.read();
    let target = interaction.selected_ids.iter().find_map(|id| {
        if let Some(entity) = crate::editor_interaction::energy_door_target_entity(id) {
            return model.doors.find(|door| door.id == entity).map(InspectedTarget::Door);
        }
        crate::editor_interaction::catalogue::resolve(&view, id)
            .map(|(family, index)| InspectedTarget::Entity(id.as_str(), family, index))
    });
    let Some(target) = target else {
        return summary(model, snapshot, config, key, locale, windows);
    };
    let system = unit_system(config);
    let mut builder = PanelTreeBuilder::new(ROOT)?;
    if interaction.selected_ids.len() > 1 {
        let title = crate::editor_interaction::multi_selection::heading(&view, &interaction.selected_ids, locale).unwrap_or_else(|| format!("{} {}", interaction.selected_ids.len(), say(locale, "selected", "ausgewählt")));
        builder = builder.window_section(windows, &format!("{ROOT}.selection"), Some(ui_label(&title)?), true, &interaction.selected_ids, |selected| tree_item(format!("{ROOT}.selection.{selected}"), selected.clone()))?;
    }
    let (id, family, index) = match target {
        InspectedTarget::Entity(id, family, index) => (id, family, index),
        InspectedTarget::Door(door) => {
            let mut rows = UiFixedList::default();
            push(&mut rows, read_only_row("door.name", say(locale, "Name", "Name"), &door.name))?;
            push(&mut rows, read_only_row("door.id", say(locale, "Id", "Id"), door.id.0))?;
            push(&mut rows, read_only_row("door.surface", say(locale, "Host surface", "Tragende Fläche"), door.surface_id.0))?;
            push(&mut rows, read_only_row("door.construction", say(locale, "Construction", "Konstruktion"), door.construction_id.0))?;
            push(&mut rows, read_only_row("door.area", &units::caption(say(locale, "Area", "Fläche"), Dimension::Area, system), format!("{:.2}", system.convert(Dimension::Area, door.area_m2))))?;
            push(&mut rows, read_only_row("door.height", &units::caption(say(locale, "Height", "Höhe"), Dimension::Length, system), format!("{:.2}", system.convert(Dimension::Length, door.height_m))))?;
            push(&mut rows, read_only_row("door.sill", &units::caption(say(locale, "Sill height", "Schwellenhöhe"), Dimension::Length, system), format!("{:.2}", system.convert(Dimension::Length, door.sill_height_m))))?;
            let builder = builder.section(format!("{ROOT}.door"), Some(ui_label(say(locale, "Door", "Tür"))?), true, rows)?;
            return results_section(builder, config, locale);
        }
    };
    let kind = family.granularity.as_str();
    let entity = crate::model::EntityId(id.parse().unwrap_or(0));
    builder = match kind {
        ENERGY_GRANULARITY_SURFACE => {
            let surface = model.surfaces.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            geometry_section(builder.section(format!("{ROOT}.surface"), Some(ui_label(say(locale, "Surface", "Fläche"))?), true, surface_rows(windows, model, &surface, locale, system)?)?, windows, "surface", &id, &surface.vertices_m, SET_SURFACE_PROPERTY_ACTION_ID, locale, system)?
        }
        ENERGY_GRANULARITY_FENESTRATION => {
            let window = model.fenestrations.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            geometry_section(builder.section(format!("{ROOT}.fenestration"), Some(ui_label(say(locale, "Window", "Fenster"))?), true, fenestration_rows(windows, model, &window, locale, system)?)?, windows, "fenestration", &id, &window.vertices_m, SET_FENESTRATION_PROPERTY_ACTION_ID, locale, system)?
        }
        ENERGY_GRANULARITY_ZONE => {
            let zone = model.zones.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            builder.section(format!("{ROOT}.zone"), Some(ui_label(say(locale, "Zone", "Zone"))?), true, zone_rows(&zone, locale, system)?)?
        }
        ENERGY_GRANULARITY_SPACE => {
            let space = model.spaces.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            builder.section(format!("{ROOT}.space"), Some(ui_label(say(locale, "Space", "Raum"))?), true, space_rows(windows, model, &space, locale, system)?)?
        }
        ENERGY_GRANULARITY_HVAC => builder.section(format!("{ROOT}.hvac"), Some(ui_label(say(locale, "Ideal loads system", "Ideales Lastsystem"))?), true, hvac_rows(windows, model, entity, locale, system)?)?,
        ENERGY_GRANULARITY_LOAD => builder.section(format!("{ROOT}.load"), Some(ui_label(say(locale, "Load", "Last"))?), true, load_rows(windows, model, entity, locale, system)?)?,
        ENERGY_GRANULARITY_MATERIAL => {
            let material = model.materials.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            builder.section(format!("{ROOT}.material"), Some(ui_label(say(locale, "Material", "Material"))?), true, material_rows(&material, locale, system)?)?
        }
        ENERGY_GRANULARITY_GLAZING_MATERIAL => {
            let material = model.glazing_materials.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            builder.section(format!("{ROOT}.glazing"), Some(ui_label(say(locale, "Glazing material", "Verglasungsmaterial"))?), true, glazing_material_rows(&material, locale, system)?)?
        }
        ENERGY_GRANULARITY_GAS_MATERIAL => {
            let material = model.gas_materials.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            builder.section(format!("{ROOT}.gas"), Some(ui_label(say(locale, "Gas gap", "Gasfüllung"))?), true, gas_material_rows(&material, locale, system)?)?
        }
        ENERGY_GRANULARITY_CONSTRUCTION => {
            let construction = model.constructions.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            let builder = builder.section(format!("{ROOT}.construction"), Some(ui_label(say(locale, "Construction", "Konstruktion"))?), true, construction_rows(windows, model, &construction, locale, system)?)?;
            construction_layers_section(builder, windows, model, &construction, locale)?
        }
        ENERGY_GRANULARITY_THERMOSTAT => {
            let thermostat = model.thermostats.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            builder.section(format!("{ROOT}.thermostat"), Some(ui_label(say(locale, "Thermostat", "Thermostat"))?), true, thermostat_rows(windows, model, &thermostat, locale, system)?)?
        }
        ENERGY_GRANULARITY_SHADING => {
            let shading = model.shading_surfaces.find(|entry| entry.id == entity).ok_or_else(|| ui_error("ui.document"))?;
            geometry_section(builder.section(format!("{ROOT}.shading"), Some(ui_label(say(locale, "Shading surface", "Verschattungsfläche"))?), true, shading_rows(windows, model, &shading, locale)?)?, windows, "shading", id, &shading.vertices_m, SET_SHADING_PROPERTY_ACTION_ID, locale, system)?
        }
        ENERGY_GRANULARITY_SCHEDULE => {
            let builder = schedule_profile::profile_section(builder, windows, &view, &family.family, index, locale)?;
            entities::family_sections(builder, windows, &view, family, index, id, locale, system)?
        }
        _ => entities::family_sections(builder, windows, &view, family, index, id, locale, system)?,
    };
    builder = entities::coverage_section(builder, family, locale)?;
    if family.family == "air_loops" {
        builder = entities::air_design_section(builder, windows, &view, id, locale, system)?;
    }
    if family.family == "surfaces" {
        builder = entities::adjacency_section(builder, windows, &view, id, locale)?;
    }
    builder = entities::entity_actions(builder, windows, family, id, locale)?;
    if family.family == "zones" {
        builder = entities::bundles::section(builder, windows, &view, &interaction.selected_ids, locale)?;
        builder = entities::library_section(builder, windows, Some(id), locale)?;
    }
    results_section(builder, config, locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
