//! 🔍️ CAD play app panel — the inspection panel: the field groups for whatever is selected
//! (object multi-selection, a primitive slot, a reference overlay, a node), or a schema summary.

use semio_s_artifact_cad_cad_picking as picking;
use std::hash::{Hash, Hasher};
use semio_s_artifact_cad_cad_modes::annotations::{annotation_caption, annotation_kind_label};
use semio_s_artifact_cad_cad_interaction::{exact_measures, parameters, surface_area, value_title, CommitScene};
use semio_s_artifact_cad_cad_interaction::operands::{ComponentFacts, Element};
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::object_name, editor::cad::terminology::typology_label, editor::cad::terminology::node_name, editor::cad::terminology::layer_name, editor::cad::terminology::material_name, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_pane_suffix, entry_text, euler_degrees, CAD_MIXED, ui_label, ui_value_map, ui_value_text, CadPlayView};
use semio_s_artifact_cad_cad_model::geometry::{cad_presented_objects, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{CadLayer, CAD_MATERIALS};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::Trigger;
use semio_plugin::UiText;
use semio_ui_contract as ui;
use semio_s_artifact_cad_cad_inferences::object_scale_json;
use semio_s_artifact_cad_cad_model::{snapshot::CadNode, snapshot::CadPaneId};
use semio_plugin::tree_item;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action;
use semio_plugin::BuiltNode;
use semio_ui_locale::{Locale, LocalizedLabel};
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

#[path = "🏗️aec-stats/🦀️.rs"]
mod aec_stats;

//#region 🔖️Constants
pub const CAD_PLAY_BODY_PROPERTIES: &str = "cad.play.properties";
/// 🪟️ The windowed section the selected object ids are listed in — the node key the host reports its
/// open/scroll window for.
pub const IDS_SECTION: &str = "cad-play-inspector.ids";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(CAD_PLAY_BODY_PROPERTIES.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render

const ROOT: &str = "cad-play-inspector";

fn push(fields: &mut UiFixedList<BuiltNode>, node: UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<()> {
    fields.try_push(node?).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "cad inspector field admission failed"))
}

/// 🧾️ One read-only `label` / `value` row.
fn read_only(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<()> {
    push(fields, read_only_row(id, label, value))
}

/// 🧾️ The bare `label` / `value` row node, for the windowed sections that collect their entries
/// first and materialise only the slice the host asked for.
fn read_only_row(id: &str, label: &str, value: impl std::fmt::Display) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{id}"), ui_label(label)?, Some(value.to_string()))
}

fn vec3(value: [f64; 3]) -> String {
    format!("{}, {}, {}", value[0], value[1], value[2])
}

/// 🎨️ What a colour input shows while nothing sets a colour.
const UNSET_COLOR: &str = "#8da0af";
/// 🚫️ The picker value that clears an assignment.
const NONE: &str = "none";

fn control_error() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "cad inspector control admission failed")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(control_error)
}

/// 🔗️ `builder` dispatching `action` with `args` when its value changes; the host merges that value under `value`.
/// 🔗️ `builder` bound to `action` on the trigger its control fires: a text, number or colour field fires `Commit` when its draft is
/// accepted, a switch or picker fires `Change`.
fn bound<B: HasBase>(builder: B, trigger: Trigger, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<B> {
    let (action, args) = semio_s_artifact_cad_cad_kit::cad_action(action, Some(ui_value_map(args)?))?;
    match args {
        Some(args) => builder.try_on_with(trigger, action, args).map_err(|_| control_error()),
        None => builder.try_on(trigger, action).map_err(|_| control_error()),
    }
}

/// 🧾️ One labelled row holding `control`, which takes the row label as its accessible name.
fn control_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, mut control: BuiltNode) -> UiAssemblyResult<()> {
    let label = ui_label(label)?;
    control.accessibility.label = Some(label.clone());
    let row = ui::tree_item(label).try_id(format!("{ROOT}.{id}")).map_err(|_| control_error())?.try_child(control).map_err(|_| control_error())?.try_build().map_err(|_| control_error());
    push(fields, row)
}

fn input_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, kind: InputKind, value: &str, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<()> {
    let control = ui::input(kind).value(text(value)?).commit(text("blur")?).try_id(format!("{ROOT}.{id}.input")).map_err(|_| control_error())?;
    let control = bound(control, Trigger::Commit, action, args)?.try_build().map_err(|_| control_error())?;
    control_row(fields, id, label, control)
}

fn select_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, value: &str, options: Vec<(String, String)>, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<()> {
    let mut control = ui::select(text(value)?).try_id(format!("{ROOT}.{id}.select")).map_err(|_| control_error())?;
    for (option, option_label) in options {
        control = control.try_item(text(&option)?, ui_label(option_label)?).map_err(|_| control_error())?;
    }
    let control = bound(control, Trigger::Change, action, args)?.try_build().map_err(|_| control_error())?;
    control_row(fields, id, label, control)
}

fn action_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, action: &str, args: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<()> {
    let action = semio_s_artifact_cad_cad_kit::cad_action(action, Some(ui_value_map(args)?))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, None, action))
}

fn material_options(labels: &CadLabels) -> Vec<(String, String)> {
    std::iter::once((NONE.to_string(), labels.unassigned.as_str().to_string())).chain(CAD_MATERIALS.iter().map(|material| (material.id.to_string(), material_name(material, labels).to_string()))).collect()
}

/// 🤝️ The one value all of `values` show, `None` where they differ.
fn shared<T: PartialEq>(values: impl IntoIterator<Item = T>) -> Option<T> {
    let mut values = values.into_iter();
    let first = values.next()?;
    values.all(|value| value == first).then_some(first)
}

/// 🔢️ One text row of a number shown with its unit; a mixed selection shows an empty row that says so.
fn number_row(fields: &mut UiFixedList<BuiltNode>, labels: &CadLabels, id: &str, name: &str, shown: Option<String>, field: &str) -> UiAssemblyResult<()> {
    let mut control = ui::input(InputKind::Text).value(text(shown.as_deref().unwrap_or(""))?).commit(text("blur")?).try_id(format!("{ROOT}.{id}.input")).map_err(|_| control_error())?;
    if shown.is_none() {
        control = control.placeholder(ui_label(labels.mixed.as_str())?);
    }
    let control = bound(control, Trigger::Commit, "patchSelection", vec![("field", ui_value_text(field)?)])?.try_build().map_err(|_| control_error())?;
    control_row(fields, id, name, control)
}

/// 🔘️ One switch over a flag of every selected object; a mixed selection shows it off and says so.
fn switch_row(fields: &mut UiFixedList<BuiltNode>, labels: &CadLabels, id: &str, name: &str, shown: Option<bool>, field: &str) -> UiAssemblyResult<()> {
    let name = if shown.is_some() { name.to_string() } else { format!("{name} ({})", labels.mixed.as_str()) };
    let control = ui::toggle(shown.unwrap_or(false)).try_id(format!("{ROOT}.{id}.toggle")).map_err(|_| control_error())?;
    let control = bound(control, Trigger::Change, "patchSelection", vec![("field", ui_value_text(field)?)])?.try_build().map_err(|_| control_error())?;
    control_row(fields, id, &name, control)
}

/// 🎨️ The layer, node, colour and material pickers of the selected objects, showing what they share; each edit reaches
/// every selected object through `patchSelection`.
fn object_styling_fields(envelope: &CadPlayView, labels: &CadLabels, objects: &[CadObject]) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let field = |name: &str| -> UiAssemblyResult<Vec<(&'static str, UiValue)>> { Ok(vec![("field", ui_value_text(name)?)]) };
    let unassigned = || (NONE.to_string(), labels.unassigned.as_str().to_string());
    let picker = |fields: &mut UiFixedList<BuiltNode>, id: &str, name: &str, shown: Option<Option<&str>>, mut options: Vec<(String, String)>, edit: &str| -> UiAssemblyResult<()> {
        if shown.is_none() {
            options.insert(0, (CAD_MIXED.to_string(), labels.mixed.as_str().to_string()));
        }
        select_row(fields, id, name, shown.map_or(CAD_MIXED, |value| value.unwrap_or(NONE)), options, "patchSelection", field(edit)?)
    };
    let layers = std::iter::once(unassigned()).chain(envelope.document.layers.iter().map(|layer| (layer.id.clone(), layer_name(layer, labels)))).collect();
    picker(&mut fields, "object.layer", labels.layer.as_str(), shared(objects.iter().map(|object| object.styling.layer.as_deref())), layers, "layer")?;
    let nodes = std::iter::once(unassigned()).chain(envelope.document.nodes.iter().map(|node| (node.id.clone(), node_name(node, labels)))).collect();
    picker(&mut fields, "object.node", labels.node.as_str(), shared(objects.iter().map(|object| object.styling.node.as_deref())), nodes, "node")?;
    let shown = shared(cad_presented_objects(objects, &envelope.document.layers).into_iter().map(|shown| shown.styling.color));
    input_row(&mut fields, "object.color", labels.color.as_str(), InputKind::Color, shown.flatten().as_deref().unwrap_or(UNSET_COLOR), "patchSelection", field("color")?)?;
    if objects.iter().any(|object| object.styling.color.is_some()) {
        action_row(&mut fields, "object.color.inherit", labels.inherit_color.as_str(), "patchSelection", vec![("field", ui_value_text("color")?), ("value", ui_value_text(NONE)?)])?;
    }
    picker(&mut fields, "object.material", labels.material.as_str(), shared(objects.iter().map(|object| object.styling.material.as_deref())), material_options(labels), "material")?;
    Ok(fields)
}

/// 🗂️ The layer picked in the artifact panel (`CadPlayRuntime::selected_node_ids` names it): its name, colour, material, flags and place in the layer order.
fn selected_layer_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let layer: &CadLayer = envelope.document.layers.iter().find(|layer| &layer.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        let id = || -> UiAssemblyResult<(&'static str, UiValue)> { Ok(("layerId", ui_value_text(&layer.id)?)) };
        input_row(&mut fields, "layer.name", labels.name.as_str(), InputKind::Text, &layer_name(layer, labels), "renameLayer", vec![id()?])?;
        input_row(&mut fields, "layer.color", labels.color.as_str(), InputKind::Color, layer.color.as_deref().unwrap_or(UNSET_COLOR), "setLayerColor", vec![id()?])?;
        if layer.color.is_some() {
            action_row(&mut fields, "layer.color.clear", labels.inherit_color.as_str(), "setLayerColor", vec![id()?, ("value", ui_value_text(NONE)?)])?;
        }
        select_row(&mut fields, "layer.material", labels.material.as_str(), layer.material.as_deref().unwrap_or(NONE), material_options(labels), "setLayerMaterial", vec![id()?])?;
        action_row(&mut fields, "layer.hidden", if layer.hidden { labels.show.as_str() } else { labels.hide.as_str() }, "setLayerHidden", vec![("hidden", semio_s_artifact_cad_cad_kit::ui_value_bool(!layer.hidden)), id()?])?;
        action_row(&mut fields, "layer.locked", if layer.locked { labels.unlock.as_str() } else { labels.lock.as_str() }, "setLayerLocked", vec![id()?, ("locked", semio_s_artifact_cad_cad_kit::ui_value_bool(!layer.locked))])?;
        action_row(&mut fields, "layer.up", labels.move_up.as_str(), "moveLayer", vec![id()?, ("offset", UiValue::Number(-1.0))])?;
        action_row(&mut fields, "layer.down", labels.move_down.as_str(), "moveLayer", vec![id()?, ("offset", UiValue::Number(1.0))])?;
        action_row(&mut fields, "layer.assign", labels.assign_selection.as_str(), "patchSelection", vec![("field", ui_value_text("layer")?), ("value", ui_value_text(&layer.id)?)])?;
        action_row(&mut fields, "layer.delete", labels.delete.as_str(), "deleteLayer", vec![id()?])?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.layer"), Some(ui_label(labels.layer.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🔎️ Every selected object across the four panes, with the pane it lives in — the `"cad"` domain's
/// object ids are unique across panes, so the first pane owning an id is its home.
pub(crate) fn selected_objects(envelope: &CadPlayView) -> Vec<(CadPaneId, CadObject)> {
    let mut selected = Vec::new();
    for pane in CadPaneId::all() {
        let objects = &envelope.panes.pane(pane).objects;
        for id in &envelope.interaction.ids {
            if let Some(object) = objects.iter().find(|object| &object.id == id) {
                selected.push((pane, object.clone()));
            }
        }
    }
    selected
}

/// 🎛️ One row per parameter every selected object has, in the order of the first one.
fn parameter_fields(envelope: &CadPlayView, labels: &CadLabels, selected: &[(CadPaneId, CadObject)]) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let Some((terminology, _)) = envelope.axes else { return Ok(fields) };
    let shapes = envelope.authored_shapes();
    let held: Vec<Vec<(&str, f64)>> = selected
        .iter()
        .map(|(pane, object)| {
            let computed = object.solid_handle.as_ref().is_some_and(|handle| envelope.panes.pane(*pane).geometry(*pane).is_some_and(|geometry| geometry.owned_breps.contains_key(handle)));
            parameters(object, shapes.get(&object.id).map(String::as_str), computed)
        })
        .collect();
    let locale = labels.locale();
    for (key, _) in held.first().into_iter().flatten() {
        let values: Vec<String> = held.iter().filter_map(|own| own.iter().find(|(name, _)| name == key)).map(|(_, value)| if *key == "sides" { entry_text(*value, 0, "", locale) } else { entry_text(*value, 3, "m", locale) }).collect();
        if values.len() == held.len() {
            number_row(&mut fields, labels, &format!("object.shape.{key}"), &value_title(&format!("set.{key}"), terminology, locale), shared(values), &format!("shape.{key}"))?;
        }
    }
    Ok(fields)
}

/// 🧭️ Position, rotation in degrees and scale, one field per axis.
fn placement_fields(labels: &CadLabels, objects: &[CadObject]) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let locale = labels.locale();
    let rows: [(&str, &str, &str, usize, &str, fn(&CadObject) -> [f64; 3]); 3] = [
        ("origin", "object.origin", labels.position.as_str(), 3, "m", |object| object.origin),
        ("rotation", "object.orientation", labels.rotation.as_str(), 2, "°", |object| euler_degrees(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]))),
        ("scale", "object.scale", labels.scale.as_str(), 3, "", object_scale_json),
    ];
    for (field, id, name, decimals, unit, read) in rows {
        for (axis, letter) in ["x", "y", "z"].into_iter().enumerate() {
            let shown = shared(objects.iter().map(|object| entry_text(read(object)[axis], decimals, unit, locale)));
            number_row(&mut fields, labels, &format!("{id}.{letter}"), &format!("{name} {}", letter.to_ascii_uppercase()), shown, &format!("{field}.{letter}"))?;
        }
    }
    Ok(fields)
}

/// 🗄️ How many objects' measures are kept.
const MEASURES_CAPACITY: usize = 64;

/// 🗄️ What one geometry measures, and what keeps the address its key names from being reused.
struct Measured {
    key: u64,
    _held: Box<dyn std::any::Any>,
    measures: Vec<(&'static str, f64)>,
    surface: Option<f64>,
    size: Option<[f64; 3]>,
}

thread_local! {
    static MEASURES: std::cell::RefCell<Vec<std::rc::Rc<Measured>>> = const { std::cell::RefCell::new(Vec::new()) };
    static MEASURES_COMPUTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🔢️ How many times this thread measured a geometry.
pub fn cad_measures_computed() -> usize {
    MEASURES_COMPUTED.get()
}

/// 📏️ The measures of `object` by the identity of its geometry: its shape fields and the topology it owns, or, for a
/// primitive read out of raw geometry, the composed pane. Where it stands is no part of the key, so a move measures nothing.
fn measured(envelope: &CadPlayView, pane: CadPaneId, object: &CadObject) -> std::rc::Rc<Measured> {
    let composed = envelope.panes.shared(pane);
    let owned = object.solid_handle.as_ref().and_then(|handle| composed.geometry(pane)?.owned_meshes.get(handle));
    let raw = owned.is_none() && !object.primitives.is_empty();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (&object.id, &object.typology, &object.mesh_url, &object.solid_handle).hash(&mut hasher);
    object.extent.map(|extent| extent.map(f64::to_bits)).hash(&mut hasher);
    object.scale.map(|scale| scale.map(f64::to_bits)).hash(&mut hasher);
    object.orientation.map(|turn| turn.map(f64::to_bits)).hash(&mut hasher);
    for primitive in &object.primitives {
        (&primitive.slot, &primitive.primitive_id, &primitive.kind).hash(&mut hasher);
    }
    owned.map(|lease| lease.addr()).hash(&mut hasher);
    raw.then(|| std::sync::Arc::as_ptr(composed).addr()).hash(&mut hasher);
    let key = hasher.finish();
    MEASURES.with_borrow_mut(|cache| {
        if let Some(at) = cache.iter().position(|entry| entry.key == key) {
            let entry = cache.remove(at);
            cache.push(entry.clone());
            return entry;
        }
        MEASURES_COMPUTED.set(MEASURES_COMPUTED.get() + 1);
        let scene = CommitScene::new(composed.objects.clone(), composed.geometry(pane).cloned());
        let held: Box<dyn std::any::Any> = match owned {
            Some(lease) => Box::new(lease.clone()),
            None => Box::new(raw.then(|| composed.clone())),
        };
        let size = scene.bounds(&object.id).map(|(low, high)| [0, 1, 2].map(|axis| high[axis] - low[axis]));
        let entry = std::rc::Rc::new(Measured { key, _held: held, measures: exact_measures(&scene, &object.id), surface: surface_area(&scene, &object.id), size });
        if cache.len() >= MEASURES_CAPACITY {
            cache.remove(0);
        }
        cache.push(entry.clone());
        entry
    })
}

/// 📏️ The measures of one object: length or area of a curve or sheet, volume and surface area of a solid, and the box it spans.
fn measured_fields(envelope: &CadPlayView, labels: &CadLabels, pane: CadPaneId, object: &CadObject) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let mut fields = UiFixedList::default();
    let entry = measured(envelope, pane, object);
    let locale = labels.locale();
    for (name, value) in &entry.measures {
        let (id, label, unit) = match *name {
            "volume" => ("object.volume", labels.step_volume.as_str(), "m³"),
            "area" => ("object.area", labels.step_area.as_str(), "m²"),
            _ => ("object.length", labels.curve_length.as_str(), "m"),
        };
        read_only(&mut fields, id, label, entry_text(*value, 3, unit, locale))?;
    }
    if let Some(area) = entry.surface {
        read_only(&mut fields, "object.surface", labels.surface_area.as_str(), entry_text(area, 3, "m²", locale))?;
    }
    if let Some(size) = entry.size {
        read_only(&mut fields, "object.bounds", labels.bounds.as_str(), size.map(|side| entry_text(side, 3, "m", locale)).join(" × "))?;
    }
    Ok(fields)
}

/// 🧩️ The selected faces, edges and vertices with the object each belongs to and its measures, in selection order.
pub(crate) fn selected_components(envelope: &CadPlayView) -> Vec<(Element, CadObject, ComponentFacts)> {
    let ids: Vec<&String> = envelope.interaction.ids.iter().filter(|id| id.contains('.')).collect();
    if ids.is_empty() {
        return Vec::new();
    }
    let scenes: Vec<CommitScene> = CadPaneId::all().into_iter().map(|pane| {
        let composed = envelope.panes.pane(pane);
        CommitScene::new(composed.objects.clone(), composed.geometry(pane).cloned())
    }).collect();
    ids.into_iter().filter_map(|id| scenes.iter().find_map(|scene| scene.component(id).map(|component| (component.element, component.object.clone(), component.facts())))).collect()
}

/// 🧩️ What is selected below the object: each component's kind, owner and measures. `None` when the selection names no
/// component.
fn selected_component_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let selected = selected_components(envelope);
    if selected.is_empty() {
        return None;
    }
    let locale = labels.locale();
    let kind = |element: Element| match element {
        Element::Face => labels.component_face.as_str(),
        Element::Edge => labels.component_edge.as_str(),
        Element::Vertex => labels.component_vertex.as_str(),
    };
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        if let [(element, object, facts)] = selected.as_slice() {
            read_only(&mut fields, "component.kind", labels.typology.as_str(), kind(*element))?;
            read_only(&mut fields, "component.object", labels.object.as_str(), object_name(object, envelope.axes))?;
            let position = facts.position.map(|side| entry_text(side, 3, "m", locale));
            read_only(&mut fields, "component.position", labels.position.as_str(), position.join(" · "))?;
            for (id, label, value, unit) in [("component.length", labels.curve_length.as_str(), facts.length, "m"), ("component.area", labels.surface_area.as_str(), facts.area, "m²"), ("component.radius", labels.component_radius.as_str(), facts.radius, "m")] {
                if let Some(value) = value {
                    read_only(&mut fields, id, label, entry_text(value, 3, unit, locale))?;
                }
            }
        } else {
            for element in [Element::Face, Element::Edge, Element::Vertex] {
                let count = selected.iter().filter(|(held, ..)| *held == element).count();
                if count > 0 {
                    read_only(&mut fields, &format!("component.count.{}", element.name()), kind(element), count.to_string())?;
                }
            }
            for (id, label, total, unit) in [
                ("component.length", labels.curve_length.as_str(), selected.iter().filter_map(|(.., facts)| facts.length).reduce(|sum, value| sum + value), "m"),
                ("component.area", labels.surface_area.as_str(), selected.iter().filter_map(|(.., facts)| facts.area).reduce(|sum, value| sum + value), "m²"),
            ] {
                if let Some(total) = total {
                    read_only(&mut fields, id, label, entry_text(total, 3, unit, locale))?;
                }
            }
        }
        let title = match selected.as_slice() {
            [(element, ..)] => kind(*element).to_string(),
            _ => format!("{} {}", selected.len(), labels.objects.as_str()),
        };
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.component"), Some(ui_label(&title)?), true, fields)?.build()
    };
    Some(build())
}

/// 🔍️ The selected objects' fields in the order a person asks for them: name and type, dimensions, placement, layer and
/// look, state, measures, and folded away the internal rows. Every field shows what the selection shares and edits all of
/// it. `None` when the `"cad"` selection resolves to no object in this document.
fn selected_object_section(envelope: &CadPlayView, labels: &CadLabels, windows: &TreeWindows<'_>, active_computers: &[(String, String)]) -> Option<UiAssemblyResult<BuiltNode>> {
    let selected = selected_objects(envelope);
    let (pane, object) = selected.first()?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let ids: Vec<String> = selected.iter().map(|(_, selected)| selected.id.clone()).collect();
        let objects: Vec<CadObject> = selected.iter().map(|(_, object)| object.clone()).collect();
        let mut fields = UiFixedList::default();
        let name = shared(objects.iter().map(|object| object_name(object, envelope.axes)));
        number_row(&mut fields, labels, "object.label", labels.label.as_str(), name, "label")?;
        let kind = shared(objects.iter().map(|object| typology_label(&object.typology, labels).to_string()));
        read_only(&mut fields, "object.typology", labels.typology.as_str(), kind.as_deref().unwrap_or_else(|| labels.mixed.as_str()))?;
        let mut state = UiFixedList::default();
        switch_row(&mut state, labels, "object.hidden", labels.hidden.as_str(), shared(objects.iter().map(|object| !object.visible)), "hidden")?;
        switch_row(&mut state, labels, "object.locked", labels.locked.as_str(), shared(objects.iter().map(|object| object.locked)), "locked")?;
        let mut details = UiFixedList::default();
        if let [only] = ids.as_slice() {
            read_only(&mut details, "object.id", labels.id.as_str(), only)?;
        }
        read_only(&mut details, "object.pane", labels.slot.as_str(), cad_pane_suffix(*pane))?;
        read_only(&mut details, "object.primitives", labels.primitive.as_str(), object.primitives.iter().map(|primitive| format!("{} ({})", primitive.slot, primitive.kind)).collect::<Vec<_>>().join(", "))?;
        let title = if selected.len() == 1 { labels.object.as_str().to_string() } else { format!("{} {}", selected.len(), labels.objects.as_str()) };
        let mut panel = PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.object"), Some(ui_label(&title)?), true, fields)?;
        let shape = parameter_fields(envelope, labels, &selected)?;
        if !shape.is_empty() {
            panel = panel.section(format!("{ROOT}.parameters"), Some(ui_label(typology_label(&object.typology, labels))?), true, shape)?;
        }
        panel = panel
            .section(format!("{ROOT}.placement"), Some(ui_label(labels.placement.as_str())?), true, placement_fields(labels, &objects)?)?
            .section(format!("{ROOT}.styling"), Some(ui_label(labels.layer.as_str())?), true, object_styling_fields(envelope, labels, &objects)?)?
            .section(format!("{ROOT}.state"), Some(ui_label(labels.state.as_str())?), true, state)?;
        if selected.len() == 1 {
            let measured = measured_fields(envelope, labels, *pane, object)?;
            if !measured.is_empty() {
                panel = panel.section(format!("{ROOT}.measured"), Some(ui_label(labels.measured.as_str())?), true, measured)?;
            }
        }
        panel = panel.section(format!("{ROOT}.details"), Some(ui_label(labels.details.as_str())?), false, details)?;
        if ids.len() > 1 {
            panel = panel.window_section(windows, IDS_SECTION, Some(ui_label(labels.id.as_str())?), false, &ids, |id| read_only_row(&format!("ids.{id}"), labels.id.as_str(), id))?;
        }
        aec_stats::append_sections(panel, envelope, labels, active_computers, Some(&selected))?.build()
    };
    Some(build())
}

/// 🔍️ The selected object's fields when the `"cad"` domain selects one, else the document summary
/// (schema, active utility, object count across the four panes).
/// 🩹️ One `patchCadPlayReference` row — a bounded edit (a boolean `value` or a numeric `delta`) on
/// one field of the selected reference, dispatched through the real `ChangeReference*`/
/// `MoveReference` mutation path.
fn reference_patch_row(fields: &mut UiFixedList<BuiltNode>, id: &str, label: &str, model_definition_id: &str, reference_id: &str, field: &str, value: Option<bool>, delta: Option<f64>) -> UiAssemblyResult<()> {
    let mut entries: Vec<(&'static str, UiValue)> = Vec::new();
    if let Some(delta) = delta {
        entries.push(("delta", UiValue::Number(delta)));
    }
    entries.push(("field", ui_value_text(field)?));
    entries.push(("modelDefinitionId", ui_value_text(model_definition_id)?));
    entries.push(("referenceId", ui_value_text(reference_id)?));
    if let Some(value) = value {
        entries.push(("value", ui_value_text(if value { "true" } else { "false" })?));
    }
    let action = semio_s_artifact_cad_cad_kit::cad_action("patchCadPlayReference", Some(ui_value_map(entries)?))?;
    push(fields, tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, None, action))
}

/// 🖼️ The app-owned reference-overlay selection (`CadPlayRuntime::selected_reference_*`): the
/// reference's fields plus bounded edit rows.
fn selected_reference_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let model_definition_id = envelope.runtime.selected_reference_model_definition_id.as_deref()?;
    let reference_id = envelope.runtime.selected_reference_id.as_deref()?;
    let reference = envelope.document.references_by_model_definition_id.get(model_definition_id)?.iter().find(|reference| reference.id == reference_id)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        read_only(&mut fields, "reference.id", labels.id.as_str(), &reference.id)?;
        read_only(&mut fields, "reference.source", labels.source.as_str(), &reference.source_url)?;
        read_only(&mut fields, "reference.pane", labels.slot.as_str(), model_definition_id)?;
        read_only(&mut fields, "reference.width", labels.width_world.as_str(), reference.width_world)?;
        read_only(&mut fields, "reference.origin", labels.position.as_str(), vec3(reference.origin))?;
        reference_patch_row(&mut fields, "reference.hidden", if reference.hidden { labels.show.as_str() } else { labels.hide.as_str() }, model_definition_id, reference_id, "hidden", Some(!reference.hidden), None)?;
        reference_patch_row(&mut fields, "reference.locked", if reference.locked { labels.unlock.as_str() } else { labels.lock.as_str() }, model_definition_id, reference_id, "locked", Some(!reference.locked), None)?;
        reference_patch_row(&mut fields, "reference.width.grow", &format!("{} +1", labels.width_world.as_str()), model_definition_id, reference_id, "widthWorld", None, Some(1.0))?;
        reference_patch_row(&mut fields, "reference.width.shrink", &format!("{} −1", labels.width_world.as_str()), model_definition_id, reference_id, "widthWorld", None, Some(-1.0))?;
        for (axis, sign, delta) in [("x", "+", 1.0), ("x", "−", -1.0), ("y", "+", 1.0), ("y", "−", -1.0)] {
            reference_patch_row(&mut fields, &format!("reference.origin.{axis}.{}", if delta > 0.0 { "plus" } else { "minus" }), &format!("{} {} {sign}1", labels.position.as_str(), axis.to_ascii_uppercase()), model_definition_id, reference_id, &format!("origin.{axis}"), None, Some(delta))?;
        }
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.reference"), Some(ui_label(labels.reference.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🗒️ The selected dimension or note: its text (empty shows the measured value), where it stands and its deletion.
fn selected_annotation_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let annotation = envelope.document.annotations.iter().find(|row| &row.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        let id = || -> UiAssemblyResult<(&'static str, UiValue)> { Ok(("annotationId", ui_value_text(&annotation.id)?)) };
        let locale = envelope.axes.map_or(semio_ui_locale::Locale::En, |(_, locale)| locale);
        let locked = envelope.document.layers.iter().any(|layer| layer.locked && layer.id == annotation.layer);
        read_only(&mut fields, "annotation.measured", labels.annotation_measured.as_str(), annotation_caption(envelope, &semio_s_artifact_cad_cad_model::snapshot::CadAnnotation { text: String::new(), ..annotation.clone() }, locale))?;
        if locked {
            read_only(&mut fields, "annotation.text", labels.annotation_text.as_str(), &annotation.text)?;
            for (axis, field, label) in [(0, "offset.x", labels.annotation_offset_x), (1, "offset.y", labels.annotation_offset_y), (2, "offset.z", labels.annotation_offset_z)] {
                read_only(&mut fields, &format!("annotation.{field}"), label.as_str(), annotation.offset[axis])?;
            }
            read_only(&mut fields, "annotation.layer", labels.layer.as_str(), if annotation.layer.is_empty() { labels.unassigned.as_str() } else { &annotation.layer })?;
        } else {
            input_row(&mut fields, "annotation.text", labels.annotation_text.as_str(), InputKind::Text, &annotation.text, "patchAnnotation", vec![id()?, ("field", ui_value_text("text")?)])?;
            for (axis, field, label) in [(0, "offset.x", labels.annotation_offset_x), (1, "offset.y", labels.annotation_offset_y), (2, "offset.z", labels.annotation_offset_z)] {
                input_row(&mut fields, &format!("annotation.{field}"), label.as_str(), InputKind::Number, &annotation.offset[axis].to_string(), "patchAnnotation", vec![id()?, ("field", ui_value_text(field)?)])?;
            }
            let layers = std::iter::once((NONE.to_string(), labels.unassigned.as_str().to_string())).chain(envelope.document.layers.iter().map(|layer| (layer.id.clone(), layer_name(layer, labels)))).collect();
            select_row(&mut fields, "annotation.layer", labels.layer.as_str(), if annotation.layer.is_empty() { NONE } else { &annotation.layer }, layers, "patchAnnotation", vec![id()?, ("field", ui_value_text("layer")?)])?;
            action_row(&mut fields, "annotation.delete", labels.remove_entry.as_str(), "deleteAnnotation", vec![id()?])?;
        }
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.annotation"), Some(ui_label(annotation_kind_label(&annotation.kind, labels))?), true, fields)?.build()
    };
    Some(build())
}

/// 📐️ The selected construction plane: its name, origin and deletion.
fn selected_plane_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let plane = envelope.document.construction_planes.iter().find(|row| &row.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        let id = || -> UiAssemblyResult<(&'static str, UiValue)> { Ok(("planeId", ui_value_text(&plane.id)?)) };
        let locked = envelope.document.layers.iter().any(|layer| layer.locked && layer.id == plane.layer);
        if locked {
            read_only(&mut fields, "plane.label", labels.plane_label.as_str(), &plane.label)?;
            read_only(&mut fields, "plane.layer", labels.layer.as_str(), if plane.layer.is_empty() { labels.unassigned.as_str() } else { &plane.layer })?;
        } else {
            input_row(&mut fields, "plane.label", labels.plane_label.as_str(), InputKind::Text, &plane.label, "renameConstructionPlane", vec![id()?])?;
            let layers = std::iter::once((NONE.to_string(), labels.unassigned.as_str().to_string())).chain(envelope.document.layers.iter().map(|layer| (layer.id.clone(), layer_name(layer, labels)))).collect();
            select_row(&mut fields, "plane.layer", labels.layer.as_str(), if plane.layer.is_empty() { NONE } else { &plane.layer }, layers, "renameConstructionPlane", vec![("field", ui_value_text("layer")?), id()?])?;
            action_row(&mut fields, "plane.delete", labels.remove_entry.as_str(), "deleteConstructionPlane", vec![id()?])?;
        }
        read_only(&mut fields, "plane.origin", labels.plane_origin.as_str(), vec3(plane.origin))?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.plane"), Some(ui_label(labels.construction_plane.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🌿️ The document-tree node selection (`CadPlayRuntime::selected_node_ids`): read-only rows.
fn selected_node_section(envelope: &CadPlayView, labels: &CadLabels) -> Option<UiAssemblyResult<BuiltNode>> {
    let first = envelope.runtime.selected_node_ids.first()?;
    let node: &CadNode = envelope.document.nodes.iter().find(|node| &node.id == first)?;
    let build = || -> UiAssemblyResult<BuiltNode> {
        let mut fields = UiFixedList::default();
        read_only(&mut fields, "node.id", labels.id.as_str(), &node.id)?;
        read_only(&mut fields, "node.label", labels.label.as_str(), &node_name(node, labels))?;
        let members: Vec<String> = CadPaneId::all().into_iter().flat_map(|pane| envelope.panes.pane(pane).objects.iter().filter(|object| object.styling.node.as_ref() == Some(&node.id)).map(|object| object_name(object, envelope.axes))).collect();
        read_only(&mut fields, "node.members", labels.members.as_str(), members.join(", "))?;
        action_row(&mut fields, "node.assign", labels.assign_selection.as_str(), "patchSelection", vec![("field", ui_value_text("node")?), ("value", ui_value_text(&node.id)?)])?;
        PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.node"), Some(ui_label(labels.node.as_str())?), true, fields)?.build()
    };
    Some(build())
}

/// 🧲️ What the pick engine offers on one pane, at the visibility its model definition defaults to:
/// the typology object rows, the kernel primitive targets behind them, and the per-typology row
/// counts — React's `ModelStatsPane`/`SelectionPropertiesPane` summary, derived once here so both
/// renderers read the same numbers.
pub(crate) struct PaneGeometryCensus {
    pub objects: usize,
    pub primitives: usize,
    pub by_typology: Vec<(String, usize)>,
}

pub(crate) fn pane_geometry_census(envelope: &CadPlayView, pane: CadPaneId) -> PaneGeometryCensus {
    let model_definition_id = pane.model_definition_id();
    let composed = envelope.panes.pane(pane);
    let (objects, geometry) = (composed.objects.as_slice(), composed.geometry(pane));
    if objects.is_empty() && geometry.is_none() {
        return PaneGeometryCensus { objects: 0, primitives: 0, by_typology: Vec::new() };
    }
    let targets = picking::create_spatial_pick_targets(objects, geometry, Some(model_definition_id));
    let targets = picking::filter_spatial_pick_targets_for_active_view(targets, Some(model_definition_id));
    let visibility = picking::spatial_scene_kind_toggles_for_model_definition(Some(model_definition_id), &picking::default_spatial_primitive_toggles());
    let targets = picking::filter_spatial_pick_targets_for_visibility(targets, visibility);
    let mut by_typology: Vec<(String, usize)> = Vec::new();
    for typology_id in semio_s_artifact_cad_cad_typology::model_definition_typology_ids(Some(model_definition_id)) {
        let count = objects.iter().filter(|object| object.typology == typology_id).count();
        if count > 0 {
            by_typology.push((typology_id, count));
        }
    }
    PaneGeometryCensus { objects: targets.iter().filter(|target| picking::pick_target_primitive_kind(target).is_none()).count(), primitives: targets.iter().filter(|target| picking::pick_target_primitive_kind(target).is_some()).count(), by_typology }
}

/// 🧲️ Appends the per-pane pick census under the summary rows — the counts React's `ModelStatsPane`
/// shows, derived from the shared pick engine so both renderers report the same numbers.
fn push_geometry_census(fields: &mut UiFixedList<BuiltNode>, envelope: &CadPlayView, labels: &CadLabels) -> UiAssemblyResult<()> {
    for pane in CadPaneId::all() {
        let census = pane_geometry_census(envelope, pane);
        if census.objects == 0 && census.primitives == 0 {
            continue;
        }
        let suffix = cad_pane_suffix(pane);
        read_only(fields, &format!("geometry.{suffix}.objects"), labels.objects.as_str(), format!("{} · {suffix}", census.objects))?;
        read_only(fields, &format!("geometry.{suffix}.primitives"), labels.primitive.as_str(), format!("{} · {suffix}", census.primitives))?;
        for (typology_id, count) in census.by_typology {
            read_only(fields, &format!("geometry.{suffix}.typology.{typology_id}"), typology_label(&typology_id, labels), count)?;
        }
    }
    Ok(())
}

pub fn build_properties_panel(envelope: &CadPlayView, labels: &CadLabels, active_utility: Option<&str>, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    build_properties_panel_with_computers(envelope, labels, active_utility, windows, &[])
}

pub fn build_properties_panel_with_computers(envelope: &CadPlayView, labels: &CadLabels, active_utility: Option<&str>, windows: &TreeWindows<'_>, active_computers: &[(String, String)]) -> UiAssemblyResult<BuiltNode> {
    if let Some(section) = selected_object_section(envelope, labels, windows, active_computers).or_else(|| selected_component_section(envelope, labels)).or_else(|| selected_reference_section(envelope, labels)).or_else(|| selected_annotation_section(envelope, labels)).or_else(|| selected_plane_section(envelope, labels)).or_else(|| selected_layer_section(envelope, labels)).or_else(|| selected_node_section(envelope, labels)) {
        return section;
    }
    let objects = CadPaneId::all().into_iter().map(|pane| envelope.panes.pane(pane).objects.len()).sum::<usize>();
    let mut rows = UiFixedList::default();
    push(&mut rows, tree_item("cad-play-inspector.empty", ui_label(labels.select_to_edit.as_str())?))?;
    push(&mut rows, tree_item("cad-play-inspector.schema", ui_label(format!("{}: {}", labels.schema.as_str(), envelope.document.schema))?))?;
    push(&mut rows, tree_item("cad-play-inspector.utility", ui_label(format!("{}: {}", labels.utility.as_str(), active_utility.unwrap_or(labels.none_placeholder.as_str())))?))?;
    push(&mut rows, tree_item("cad-play-inspector.objects", ui_label(format!("{}: {objects}", labels.objects.as_str()))?))?;
    push_geometry_census(&mut rows, envelope, labels)?;
    if active_computers.iter().any(|(module_id, stat_id)| module_id == "spatial-shape" && stat_id == "spatial.shape.geometry") {
        let shape_objects = envelope.panes.pane(CadPaneId::Shape).objects.len();
        let locale = labels.locale();
        read_only(&mut rows, "computer.spatial.shape.geometry.objectCount", &format!("{} {}", labels.pane_shape.as_str(), labels.objects.as_str()), entry_text(shape_objects as f64, 0, "", locale))?;
        match aec_stats::measure_shape_geometry(envelope) {
            Some([solid_count, volume, area, size_x, size_y, size_z]) => {
                read_only(&mut rows, "computer.spatial.shape.geometry.solidCount", labels.solids.as_str(), entry_text(solid_count, 0, "", locale))?;
                read_only(&mut rows, "computer.spatial.shape.geometry.totalVolume", labels.step_volume.as_str(), entry_text(volume, 3, "m³", locale))?;
                read_only(&mut rows, "computer.spatial.shape.geometry.totalSurfaceArea", labels.surface_area.as_str(), entry_text(area, 3, "m²", locale))?;
                for (id, value, axis) in [("sizeX", size_x, "X"), ("sizeY", size_y, "Y"), ("sizeZ", size_z, "Z")] {
                    read_only(&mut rows, &format!("computer.spatial.shape.geometry.{id}"), &format!("{} {axis}", labels.bounds.as_str()), entry_text(value, 3, "m", locale))?;
                }
            }
            None => {
                let unavailable = if locale == Locale::De { "Geometrie nicht verfügbar" } else { "Geometry unavailable" };
                read_only(&mut rows, "computer.spatial.shape.geometry.unavailable", labels.bounds.as_str(), unavailable)?;
            }
        }
    }
    let mut layer_rows = UiFixedList::default();
    action_row(&mut layer_rows, "layers.add", labels.add_layer.as_str(), "addLayer", Vec::new())?;
    let panel = PanelTreeBuilder::new("cad-play-inspector")?
        .section("cad-play-inspector.summary", Some(ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?), true, rows)?;
    aec_stats::append_sections(panel, envelope, labels, active_computers, None)?
        .section("cad-play-inspector.layers", Some(ui_label(labels.layers.as_str())?), true, layer_rows)?
        .build()
}

//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
