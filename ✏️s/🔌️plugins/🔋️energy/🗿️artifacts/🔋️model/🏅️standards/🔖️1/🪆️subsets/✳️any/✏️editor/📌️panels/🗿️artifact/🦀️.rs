//! 🗿️ Energy model editor panel — the artifact tree (outliner): every document entity as one row,
//! in the order a building modeller reads a model (site, then the zones with their spaces, surfaces
//! and windows, then the free-standing shading, then the catalogues those surfaces reference, then
//! the loads, controls, plant and schedules that drive them).
//!
//! 🕹️ The tree is bound to the framework-owned `"energyModel"` interaction domain and every row's key
//! is the RAW `EntityId` (`energy_target_id`), so a row click, a 3d viewport pick and the inspector
//! address the ONE selection. A pick row carries NO argument map of its own: it declares its
//! `granularity` and the tree carries ONE `interactionSelect` binding for all of them, which is what
//! keeps a whole document's worth of rows off the process-wide `UiValue` argument arena.
//!
//! 🪟️ The tree is VIRTUALISED, never paged: every container (each section, each zone, each surface)
//! stamps the full `total` of its logical child list and materialises only the window the host asked
//! for (`TreeWindows::for_body`, threaded in from the editor's `render_body`). There is no `+N` row,
//! no row quota and no starvation — a closed container costs one stamped `total` and nothing else, and
//! scrolling or expanding asks the host for the next slice.
//!
//! 🗂️ Every persisted collection of the catalogue is listed and picked by its target id (schedules, room air
//! models, adjacencies and output variables carry prefixed ids), and a family the engine does not take at face
//! value says so in its rows.

use crate::editor_interaction::catalogue::{self, Family};
use crate::editor_interaction::{
    energy_door_target_id, energy_target_id, EnergyModelInteractionSnapshot, ENERGY_GRANULARITY_DOOR, ENERGY_GRANULARITY_CONSTRUCTION, ENERGY_GRANULARITY_FENESTRATION, ENERGY_GRANULARITY_GAS_MATERIAL, ENERGY_GRANULARITY_GLAZING_MATERIAL, ENERGY_GRANULARITY_MATERIAL, ENERGY_GRANULARITY_SHADING,
    ENERGY_GRANULARITY_SPACE, ENERGY_GRANULARITY_SURFACE, ENERGY_GRANULARITY_ZONE, ENERGY_MODEL_INTERACTION_DOMAIN,
};
use crate::editor_commands::{surface_class_id, ui_label, ENERGY_MODEL_EDITOR_CONTROLLER_ID};
use crate::model::{Construction, Fenestration, GasMaterial, GlazingMaterial, Material, ShadingSurface, Space, Surface, Zone};
use crate::snapshot::state::{EnergyModelView, EnergyRowsView};
use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::plugin_app_close_prelude::Buildable;
use semio_plugin::plugin_app_close_prelude::BuiltNode;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_ui_contract::Label as UiLabel;
use semio_plugin::row_target;
use semio_plugin::tree_window_indexed_item;
use semio_ui_locale::Locale;
use crate::editor_config::display_units::{Dimension, UnitSystem};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const BODY_KEY: &str = "energy.model.artifact";
/// 🌳️ Id namespace every SECTION key is minted under; entity row keys stay RAW `EntityId`s.
pub const TREE_NAMESPACE: &str = "energy-model-artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), group: PanelGroup::Workbench, body_key: Some(BODY_KEY.into()), children: Vec::new() }
}
//#endregion 🔖️Definition

//#region 🗣️Language
/// 🗣️ Picks one of the two authored languages for the OS-owned locale — the same helper the
/// simulation window uses, rather than a terminology roster this editor does not have.
fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    if locale == Locale::De {
        de
    } else {
        en
    }
}

/// 🗣️ The authored title of the site row in `locale`, the catalog string the artifact tree renders.
pub fn site_label(locale: Locale) -> &'static str {
    say(locale, "Site", "Standort")
}
//#endregion 🗣️Language

//#region 🔖️UiValues
fn capacity_error(what: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", what)
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| capacity_error("energy artifact UI text admission failed"))
}

fn ui_value_text(value: impl AsRef<str>) -> UiAssemblyResult<UiValue> {
    UiText::try_from_str(value.as_ref()).map(UiValue::Text).ok_or_else(|| capacity_error("energy artifact UI text admission failed"))
}

/// 🗺️ `UiMapBuilder` admits keys in ascending order only, so every caller lists them sorted.
fn ui_value_map(values: impl IntoIterator<Item = (&'static str, UiValue)>) -> UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| capacity_error("energy artifact UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| capacity_error("energy artifact UI map entry admission failed"))?;
    }
    Ok(UiValue::Map(builder.finish()))
}
//#endregion 🔖️UiValues

//#region 🔖️Formatting
/// 🔢️ Display spelling of one scalar: two decimals, typographic minus, no exponent — every quantity
/// a building model shows in a tree row (m², m³, W/m²K) is a human-scale number.
fn scalar(value: f64) -> String {
    let text = format!("{value:.2}");
    match text.strip_prefix('-') {
        Some(rest) => format!("−{rest}"),
        None => text,
    }
}

pub fn zone_label(zone: &Zone, system: UnitSystem) -> String {
    format!("{} · {} {}", zone.name, scalar(system.convert(Dimension::Volume, zone.volume_m3)), system.symbol(Dimension::Volume))
}

pub fn space_label(space: &Space, system: UnitSystem) -> String {
    format!("{} · {} {}", space.name, scalar(system.convert(Dimension::Area, space.floor_area_m2)), system.symbol(Dimension::Area))
}

pub fn surface_label(surface: &Surface) -> String {
    format!("{} · {}", surface.name, surface_class_id(surface.class))
}

pub fn fenestration_label(fenestration: &Fenestration, system: UnitSystem) -> String {
    format!("{} · {} {}", fenestration.name, scalar(system.convert(Dimension::Area, fenestration.area_m2)), system.symbol(Dimension::Area))
}

pub fn shading_label(shading: &ShadingSurface) -> String {
    format!("{} · {} pt", shading.name, shading.vertices_m.len())
}

pub fn material_label(material: &Material) -> String {
    format!("{} · {} m · {} W/mK", material.name, scalar(material.thickness_m), scalar(material.conductivity_w_m_k))
}

pub fn glazing_material_label(material: &GlazingMaterial) -> String {
    format!("{} · {} m", material.name, scalar(material.thickness_m))
}

pub fn gas_material_label(material: &GasMaterial) -> String {
    format!("{} · {} m · {:?}", material.name, scalar(material.thickness_m), material.gas)
}

pub fn construction_label(construction: &Construction) -> String {
    format!("{} · {} layers", construction.name, construction.layer_material_ids.len())
}

pub fn site_description(model: &EnergyRowsView<'_>) -> String {
    format!("{}° / {}° · {} m · UTC{:+}", scalar(model.site.latitude_deg), scalar(model.site.longitude_deg), scalar(model.site.elevation_m), model.site.time_zone_hours)
}
//#endregion 🔖️Formatting

//#region 🔖️Rows
/// 📍️ The site has no `EntityId`, so it cannot be a domain target. Its row instead dispatches the
/// framework's own CLEARING pick — `merge: replace` with an EMPTY target list, which the framework
/// documents as "clears selection while hover remains" — and the inspector's no-selection body is
/// exactly where the site's editable form lives. So clicking "Site" opens the site form. The row is a plain
/// entity row whose target only selects, never mutates.
fn site_row_target() -> UiAssemblyResult<semio_plugin::RowTarget> {
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(Vec::new()));
    let args = ui_value_map([("domainId", ui_value_text(ENERGY_MODEL_INTERACTION_DOMAIN)?), ("merge", ui_value_text("replace")?), ("method", ui_value_text("pick")?), ("targets", ui_value_text(targets)?)])?;
    row_target(ENERGY_MODEL_EDITOR_CONTROLLER_ID, Some(args), Some(INTERACTION_SELECT_ACTION_ID))
}

/// ➖️ How a row reports the framework-owned selection and hover it belongs to. Selection is the row's own
/// `selected` state (`aria-selected` in the host); hover additionally rides in the label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkedAs {
    Unmarked,
    Hovered,
    Selected,
}

impl MarkedAs {
    /// 🔄️ The marker a hovered row prefixes its label with.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Hovered => "○ ",
            Self::Unmarked | Self::Selected => "",
        }
    }

    fn of(interaction: &EnergyModelInteractionSnapshot, id: &str) -> Self {
        if interaction.selected_ids.iter().any(|marked| marked == id) {
            Self::Selected
        } else if interaction.hovered_ids.iter().any(|marked| marked == id) {
            Self::Hovered
        } else {
            Self::Unmarked
        }
    }
}

/// 👆️ One selectable entity row, unbuilt: keyed by the raw `EntityId` and declaring the granularity
/// it picks at. It authors NO argument map and no row actions — the ONE `interactionSelect` the
/// tree itself carries turns a click on this key into a pick of `{granularity, id}`.
fn entity_item(id: &str, granularity: &str, label: &str, description: &str, icon: &str, dimmed: bool, marked: MarkedAs) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let label = format!("{}{label}", marked.prefix());
    let item = ui::tree_item(UiLabel(UiText::clipped(&label))).icon(ui_text(icon)?).description(UiText::clipped(description)).dimmed(dimmed).granularity(ui_text(granularity)?);
    let item = if marked == MarkedAs::Selected { item.selected(true) } else { item };
    item.try_id(id).map_err(|_| capacity_error("energy artifact row id admission failed"))
}

/// 🍃️ A leaf entity row — an [`entity_item`] with no children of its own.
fn entity_row(id: &str, granularity: &str, label: &str, description: &str, icon: &str, dimmed: bool, marked: MarkedAs) -> UiAssemblyResult<BuiltNode> {
    entity_item(id, granularity, label, description, icon, dimmed, marked)?.default_open(false).try_build().map_err(|_| capacity_error("energy artifact row assembly failed"))
}

//#endregion 🔖️Rows

//#region 🔖️Sections
fn section_label(noun: &str, count: usize) -> UiAssemblyResult<UiLabel> {
    ui_label(format!("{noun} ({count})"))
}

/// ⛏️ The site: one read-only row. The site is a singleton with no `EntityId`, so it is picked from
/// the inspector's own document summary rather than from a domain target.
fn site_row(model: &EnergyRowsView<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{TREE_NAMESPACE}.site.row");
    let item = ui::tree_item(UiLabel(UiText::clipped(site_label(locale)))).icon(ui_text("globe")?).description(UiText::clipped(&site_description(model))).dimmed(false).default_open(false);
    let item = item.try_id(&row_id).map_err(|_| capacity_error("energy artifact site row id admission failed"))?.target(site_row_target()?);
    item.try_build().map_err(|_| capacity_error("energy artifact site row assembly failed"))
}

/// 🏘️ Everything one zone owns, as the ONE logical child list its container stamps a `total` over:
/// its spaces first, then its surfaces — each of which nests its own windows. Only row positions are held.
enum ZoneChild {
    Space(usize),
    Surface(usize),
}

fn zone_children(model: &EnergyRowsView<'_>, zone: &Zone) -> Vec<ZoneChild> {
    let id = zone.id;
    let spaces = model.spaces.positions(|space| space.zone_id == id).into_iter().map(ZoneChild::Space);
    let surfaces = model.surfaces.positions(|surface| surface.zone_id == id).into_iter().map(ZoneChild::Surface);
    spaces.chain(surfaces).collect()
}

fn missing_row() -> PluginAssemblyError {
    capacity_error("energy artifact row vanished from the native state")
}

/// 👶️ One zone row and its window of children. The zone reports how many spaces and surfaces it
/// owns whatever the host materialises, so the scrollbar spans the whole zone from first paint.
fn zone_row(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, interaction: &EnergyModelInteractionSnapshot, locale: Locale, system: UnitSystem, zone: &Zone) -> UiAssemblyResult<BuiltNode> {
    let zone_id = energy_target_id(zone.id);
    let item = entity_item(&zone_id, ENERGY_GRANULARITY_ZONE, &zone_label(zone, system), say(locale, "Zone", "Zone"), "box", !zone.conditioned, MarkedAs::of(interaction, &zone_id))?;
    let children = zone_children(model, zone);
    tree_window_indexed_item(windows, item, &zone_id, true, children.len(), |index| match children.get(index).ok_or_else(missing_row)? {
        ZoneChild::Space(at) => {
            let space = model.spaces.get(*at).ok_or_else(missing_row)?;
            let space_id = energy_target_id(space.id);
            entity_row(&space_id, ENERGY_GRANULARITY_SPACE, &space_label(&space, system), say(locale, "Space", "Raum"), "layout-grid", false, MarkedAs::of(interaction, &space_id))
        }
        ZoneChild::Surface(at) => surface_row(windows, model, interaction, locale, system, &model.surfaces.get(*at).ok_or_else(missing_row)?),
    })
}

/// 🟫️ One surface row with its own windows nested inside it — the third level of the hierarchy, and
/// its own window container, so a wall with a hundred openings costs the first paint one row.
fn surface_row(windows: &TreeWindows<'_>, model: &EnergyRowsView<'_>, interaction: &EnergyModelInteractionSnapshot, locale: Locale, system: UnitSystem, surface: &Surface) -> UiAssemblyResult<BuiltNode> {
    let construction_id = surface.construction_id;
    let dangling = !model.constructions.holds(|entry| entry.id == construction_id);
    let surface_id = energy_target_id(surface.id);
    let item = entity_item(&surface_id, ENERGY_GRANULARITY_SURFACE, &surface_label(surface), say(locale, "Surface", "Fläche"), "square", dangling, MarkedAs::of(interaction, &surface_id))?;
    let owner = surface.id;
    let openings = model.fenestrations.positions(|window| window.surface_id == owner);
    let doors = model.doors.positions(|door| door.surface_id == owner);
    tree_window_indexed_item(windows, item, &surface_id, true, openings.len() + doors.len(), |index| {
        if index < openings.len() {
            let window = model.fenestrations.get(openings[index]).ok_or_else(missing_row)?;
            let window_id = energy_target_id(window.id);
            entity_row(&window_id, ENERGY_GRANULARITY_FENESTRATION, &fenestration_label(&window, system), say(locale, "Window", "Fenster"), "app-window", false, MarkedAs::of(interaction, &window_id))
        } else {
            let door = model.doors.get(*doors.get(index - openings.len()).ok_or_else(missing_row)?).ok_or_else(missing_row)?;
            let door_id = energy_door_target_id(door.id);
            let label = format!("{} · {} {}", door.name, scalar(system.convert(Dimension::Area, door.area_m2)), system.symbol(Dimension::Area));
            entity_row(&door_id, ENERGY_GRANULARITY_DOOR, &label, say(locale, "Door", "Tür"), "frame", false, MarkedAs::of(interaction, &door_id))
        }
    })
}

/// 🧭️ Maps one flat index over consecutive families to `(family, position)`.
fn locate(counts: &[usize], mut index: usize) -> Option<(usize, usize)> {
    for (family, count) in counts.iter().enumerate() {
        if index < *count {
            return Some((family, index));
        }
        index -= count;
    }
    None
}

/// 🗂️ The catalogue families one section lists, flattened into one windowed list.
fn family_total(view: &EnergyModelView<'_>, families: &[&Family]) -> usize {
    families.iter().map(|family| catalogue::count(view, &family.family)).sum()
}

fn family_row(view: &EnergyModelView<'_>, families: &[&Family], interaction: &EnergyModelInteractionSnapshot, locale: Locale, index: usize) -> UiAssemblyResult<BuiltNode> {
    let counts: Vec<usize> = families.iter().map(|family| catalogue::count(view, &family.family)).collect();
    let (at, position) = locate(&counts, index).ok_or_else(missing_row)?;
    let family = families[at];
    let row = catalogue::row(view, &family.family, position).ok_or_else(missing_row)?;
    let id = catalogue::target_id(family, &row, position);
    let description = match catalogue::family_note(&family.family, locale) {
        Some(note) => format!("{} · {note}", family.label.get(locale)),
        None => family.label.get(locale).to_string(),
    };
    entity_row(&id, &family.granularity, &catalogue::title(view, family, &row, position, locale), &description, &family.icon, false, MarkedAs::of(interaction, &id))
}

/// 🧺️ The sections after the geometry and fabric ones: `(key, default open, families)`.
fn family_sections() -> Vec<(&'static str, Vec<&'static Family>)> {
    let group = |group: &str| catalogue::families().iter().filter(|family| family.group == group).collect::<Vec<_>>();
    let grouping = ["space_lists", "thermal_enclosures", "adjacency_pairs"].iter().filter_map(|key| catalogue::family(key)).collect();
    vec![("loads", group("loads")), ("controls", group("controls")), ("hvac", group("hvac")), ("generation", group("generation")), ("schedules", group("schedules")), ("grouping", grouping), ("outputs", group("outputs"))]
}

fn family_section_title(key: &str, locale: Locale) -> &'static str {
    match key {
        "loads" => say(locale, "Internal loads", "Innere Lasten"),
        "controls" => say(locale, "Controls", "Regelung"),
        "hvac" => say(locale, "HVAC", "Anlagentechnik"),
        "generation" => say(locale, "Energy and water", "Energie und Wasser"),
        "schedules" => say(locale, "Schedules", "Zeitpläne"),
        "grouping" => say(locale, "Grouping", "Gruppierung"),
        _ => say(locale, "Outputs", "Ausgaben"),
    }
}
//#endregion 🔖️Sections

//#region 🔖️Render
/// 🔋️ The outliner: windowed sections bound to the `"energyModel"` domain and marked from the
/// live interaction snapshot. Every container stamps its full `total`; the host decides which slice
/// of each is materialised, so the tree never truncates and never invents a `+N` row.
pub fn build_artifact_tree(snapshot: &EnergyModelSnapshot, interaction: &EnergyModelInteractionSnapshot, locale: Locale, system: UnitSystem, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let latch = crate::snapshot::state::ProjectionFault::default();
    let view = snapshot.model.read();
    let rows = view.rows(&latch);
    let tree = build_tree_rows(&view, &rows, interaction, locale, system, windows);
    latch.finish().map_err(|_| capacity_error("energy artifact row failed to project from the native state"))?;
    tree
}

fn build_tree_rows(view: &EnergyModelView<'_>, model: &EnergyRowsView<'_>, interaction: &EnergyModelInteractionSnapshot, locale: Locale, system: UnitSystem, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let placeholder = ui_label(say(locale, "None", "Keine"))?;

    let builder = PanelTreeBuilder::new(TREE_NAMESPACE)?
        .window_section(windows, &format!("{TREE_NAMESPACE}.site"), Some(ui_label(say(locale, "Site", "Standort"))?), true, std::slice::from_ref(&model.site), |_| site_row(model, locale))?;
    let builder = indexed_section(builder, windows, "zones", section_label(say(locale, "Zones", "Zonen"), model.zones.len())?, true, model.zones.len(), &placeholder, |index| {
        zone_row(windows, model, interaction, locale, system, &model.zones.get(index).ok_or_else(missing_row)?)
    })?;
    let builder = indexed_section(builder, windows, "shading", section_label(say(locale, "Shading surfaces", "Verschattungsflächen"), model.shading_surfaces.len())?, false, model.shading_surfaces.len(), &placeholder, |index| {
        let shading = model.shading_surfaces.get(index).ok_or_else(missing_row)?;
        let id = energy_target_id(shading.id);
        entity_row(&id, ENERGY_GRANULARITY_SHADING, &shading_label(&shading), say(locale, "Shading", "Verschattung"), "umbrella", shading.vertices_m.len() < 3, MarkedAs::of(interaction, &id))
    })?;
    let builder = indexed_section(builder, windows, "materials", section_label(say(locale, "Materials", "Materialien"), model.materials.len())?, false, model.materials.len(), &placeholder, |index| {
        let material = model.materials.get(index).ok_or_else(missing_row)?;
        let id = energy_target_id(material.id);
        entity_row(&id, ENERGY_GRANULARITY_MATERIAL, &material_label(&material), say(locale, "Material", "Material"), "layers", false, MarkedAs::of(interaction, &id))
    })?;
    let builder = indexed_section(builder, windows, "glazing-materials", section_label(say(locale, "Glazing materials", "Verglasungsmaterialien"), model.glazing_materials.len())?, false, model.glazing_materials.len(), &placeholder, |index| {
        let material = model.glazing_materials.get(index).ok_or_else(missing_row)?;
        let id = energy_target_id(material.id);
        entity_row(&id, ENERGY_GRANULARITY_GLAZING_MATERIAL, &glazing_material_label(&material), say(locale, "Glazing", "Verglasung"), "panel-top", false, MarkedAs::of(interaction, &id))
    })?;
    let builder = indexed_section(builder, windows, "gas-materials", section_label(say(locale, "Gas gaps", "Gasfüllungen"), model.gas_materials.len())?, false, model.gas_materials.len(), &placeholder, |index| {
        let material = model.gas_materials.get(index).ok_or_else(missing_row)?;
        let id = energy_target_id(material.id);
        entity_row(&id, ENERGY_GRANULARITY_GAS_MATERIAL, &gas_material_label(&material), say(locale, "Gas gap", "Gasfüllung"), "wind", false, MarkedAs::of(interaction, &id))
    })?;
    let builder = indexed_section(builder, windows, "constructions", section_label(say(locale, "Constructions", "Konstruktionen"), model.constructions.len())?, false, model.constructions.len(), &placeholder, |index| {
        let construction = model.constructions.get(index).ok_or_else(missing_row)?;
        let dangling = construction.layer_material_ids.iter().any(|layer| {
            !model.materials.holds(|material| material.id == *layer) && !model.glazing_materials.holds(|material| material.id == *layer) && !model.gas_materials.holds(|material| material.id == *layer)
        });
        let id = energy_target_id(construction.id);
        entity_row(&id, ENERGY_GRANULARITY_CONSTRUCTION, &construction_label(&construction), say(locale, "Construction", "Konstruktion"), "bricks", dangling, MarkedAs::of(interaction, &id))
    })?;
    let mut builder = builder;
    for (key, families) in family_sections() {
        let total = family_total(view, &families);
        builder = indexed_section(builder, windows, key, section_label(family_section_title(key, locale), total)?, false, total, &placeholder, |index| family_row(view, &families, interaction, locale, index))?;
    }
    builder
        .interaction_domain(ENERGY_MODEL_EDITOR_CONTROLLER_ID, ENERGY_MODEL_INTERACTION_DOMAIN)?
        .build()
}

/// 🪟️ One windowed section addressed by row index, with the empty-state placeholder an empty family shows.
fn indexed_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, key: &str, label: UiLabel, default_open: bool, total: usize, placeholder: &UiLabel, row: impl FnMut(usize) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<PanelTreeBuilder> {
    let id = format!("{TREE_NAMESPACE}.{key}");
    match total {
        0 => builder.window_section_or_placeholder(windows, &id, Some(label), default_open, &[] as &[()], |_| Err(missing_row()), placeholder.clone()),
        _ => builder.window_indexed_section(windows, &id, Some(label), default_open, total, row),
    }
}

pub fn render(snapshot: &EnergyModelSnapshot, interaction: &EnergyModelInteractionSnapshot, locale: Locale, system: UnitSystem, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    build_artifact_tree(snapshot, interaction, locale, system, windows)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
