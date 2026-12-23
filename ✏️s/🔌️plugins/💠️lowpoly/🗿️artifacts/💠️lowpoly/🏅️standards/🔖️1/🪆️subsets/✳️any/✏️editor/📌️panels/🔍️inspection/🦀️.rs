//! 🔍️ Lowpoly play app panel — the active object's inspector (name, smooth shading, selection summary,
//! transform utility, staged utility-param sliders).

use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{active_object, utility_params_value, LowpolyView};
use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_action, ui_label, ui_value_map, ui_value_text};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LOWPOLY_DOCUMENT_SCHEMA};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_framework_3d::mesh::operations::{self, MeshStatistics, Placement};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item_desc;
use semio_plugin::ui_node_list;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const LOWPOLY_PLAY_BODY_INSPECTION: &str = "lowpoly.play.inspection";
const ROOT: &str = "lowpoly-play-inspector";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(LOWPOLY_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn inspector_error(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("lowpoly inspector admission failed at {stage}"))
}

fn control_row(id: &str, label: semio_ui_locale::LabelText, control: semio_plugin::BuiltNode) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    ui::tree_item(ui_label(label.as_str())?)
        .try_id(id)
        .map_err(|_| inspector_error("row-id"))?
        .try_child(control)
        .map_err(|_| inspector_error("row-child"))?
        .try_build()
        .map_err(|_| inspector_error("row-build"))
}

fn inspector_utility_param_field(id: &str, label: semio_ui_locale::LabelText, key: &str, value: &serde_json::Value) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let current = value.get(key).map_or_else(|| "0".to_string(), |entry| entry.to_string());
    let (action, args) = lowpoly_action("setUtilityParam", Some(ui_value_map([("key", ui_value_text(key)?)])?))?;
    let mut number_input = ui::input(InputKind::Number)
        .value(UiText::try_from_string(current).map_err(|_| inspector_error("param-value"))?)
        .try_id(format!("{ROOT}.{id}.input"))
        .map_err(|_| inspector_error("param-input-id"))?;
    number_input = match args {
        Some(args) => number_input.try_on_with(Trigger::Change, action, args),
        None => number_input.try_on(Trigger::Change, action),
    }
    .map_err(|_| inspector_error("param-binding"))?;
    control_row(&format!("{ROOT}.{id}"), label, number_input.try_build().map_err(|_| inspector_error("param-input-build"))?)
}

/// 🔢️ A number field bound to `action` with fixed arguments; the host adds the entered `value`.
fn number_field(id: &str, label: &str, value: String, action: &str, args: &[(&'static str, &str)]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut entries = Vec::with_capacity(args.len());
    for (key, text) in args {
        entries.push((*key, ui_value_text(text)?));
    }
    let (action, args) = lowpoly_action(action, Some(ui_value_map(entries)?))?;
    let mut input = ui::input(InputKind::Number)
        .value(UiText::try_from_string(value).map_err(|_| inspector_error("number-value"))?)
        .try_id(format!("{ROOT}.{id}.input"))
        .map_err(|_| inspector_error("number-input-id"))?;
    input = match args {
        Some(args) => input.try_on_with(Trigger::Change, action, args),
        None => input.try_on(Trigger::Change, action),
    }
    .map_err(|_| inspector_error("number-binding"))?;
    ui::tree_item(ui_label(label)?)
        .try_id(format!("{ROOT}.{id}"))
        .map_err(|_| inspector_error("number-row-id"))?
        .try_child(input.try_build().map_err(|_| inspector_error("number-input-build"))?)
        .map_err(|_| inspector_error("number-row-child"))?
        .try_build()
        .map_err(|_| inspector_error("number-row-build"))
}

/// 🧾️ One labelled read-only row.
fn fact_row(entry: &(&'static str, semio_ui_locale::LabelText, String)) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    tree_item_desc(format!("{ROOT}.statistics.{}", entry.0), ui_label(entry.1.as_str())?, Some(entry.2.clone()))
}

fn rounded(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_string() } else { text.to_string() }
}

/// 📐️ Position, rotation, scale and dimensions of the object, one row per axis.
fn transform_fields(object: &LowpolyObject, measured: &MeshStatistics, labels: &LowpolyLabels) -> Vec<(&'static str, &'static str, semio_ui_locale::LabelText, f64)> {
    let dimensions: [f64; 3] = std::array::from_fn(|axis| f64::from(measured.max[axis] - measured.min[axis]) * f64::from(object.transform.scale[axis].abs()));
    [("position", labels.position, object.transform.position.map(f64::from)), ("rotation", labels.rotation, object.transform.rotation.map(f64::from)), ("scale", labels.scale_factor, object.transform.scale.map(f64::from)), ("dimensions", labels.dimensions, dimensions)]
        .into_iter()
        .flat_map(|(field, label, values)| ["x", "y", "z"].into_iter().zip(values).map(move |(axis, value)| (field, axis, label, value)))
        .collect()
}

/// 🧊️ The editable parameters of the primitive added last, when it is this object.
fn primitive_fields(params: &serde_json::Value, object_id: &str, labels: &LowpolyLabels) -> Vec<(&'static str, semio_ui_locale::LabelText, f64)> {
    let Some(held) = params.get("lastPrimitive").filter(|held| held.get("objectId").and_then(serde_json::Value::as_str) == Some(object_id)) else { return Vec::new() };
    let kind = held.get("kind").and_then(serde_json::Value::as_str).unwrap_or_default();
    let used: &[&str] = match kind {
        "box" => &["width", "height", "depth", "segments"],
        "plane" => &["width", "depth", "segments"],
        "wedge" => &["width", "height", "depth"],
        "stairs" => &["width", "height", "depth", "segments"],
        "cylinder" | "cone" | "pyramid" => &["radius", "height", "segments"],
        "tube" => &["radius", "innerRadius", "height", "segments"],
        "torus" => &["radius", "innerRadius", "segments", "rings"],
        "sphere" => &["radius", "segments", "rings"],
        _ => &["radius", "segments"],
    };
    used.iter()
        .filter_map(|&key| {
            let label = match key {
                "width" => labels.width,
                "height" => labels.height,
                "depth" => labels.depth,
                "radius" => labels.radius,
                "innerRadius" => labels.inner_radius,
                "segments" => labels.segments,
                _ => labels.rings,
            };
            Some((key, label, held.get(key)?.as_f64()?))
        })
        .collect()
}

pub fn render(view: LowpolyView<'_>, _active_utility: &str, labels: &LowpolyLabels, windows: &semio_plugin::TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let Some(object) = active_object(view) else {
        let rows = ui_node_list([
            tree_item_desc(format!("{ROOT}.empty.schema"), ui_label(format!("{}: {LOWPOLY_DOCUMENT_SCHEMA}", labels.document_schema.as_str()))?, None),
            tree_item_desc(format!("{ROOT}.empty.hint"), ui_label(labels.no_active_object.as_str())?, None),
        ])?;
        return PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.empty"), Some(ui_label(labels.object.as_str())?), true, rows)?.build();
    };
    let config = view.config;
    let params = utility_params_value(config);

    let (name_action, name_args) = lowpoly_action("patchObject", Some(ui_value_map([("objectId", ui_value_text(&object.id)?), ("field", ui_value_text("name")?)])?))?;
    let mut name_input = ui::input(InputKind::Text)
        .value(UiText::try_from_string(object.name.clone()).map_err(|_| inspector_error("name-value"))?)
        .try_id(format!("{ROOT}.object.name.input"))
        .map_err(|_| inspector_error("name-input-id"))?;
    name_input = match name_args {
        Some(args) => name_input.try_on_with(Trigger::Change, name_action, args),
        None => name_input.try_on(Trigger::Change, name_action),
    }
    .map_err(|_| inspector_error("name-binding"))?;
    let name_row = control_row(&format!("{ROOT}.object.name"), labels.name, name_input.try_build().map_err(|_| inspector_error("name-input-build"))?);

    let (smooth_action, smooth_args) = lowpoly_action("patchObject", Some(ui_value_map([("objectId", ui_value_text(&object.id)?), ("field", ui_value_text("smoothShading")?)])?))?;
    let mut smooth_toggle = ui::toggle(object.smooth_shading)
        .icon(UiText::try_from_str("sun").ok_or_else(|| inspector_error("smooth-icon"))?)
        .try_id(format!("{ROOT}.object.smooth.toggle"))
        .map_err(|_| inspector_error("smooth-input-id"))?;
    smooth_toggle = match smooth_args {
        Some(args) => smooth_toggle.try_on_with(Trigger::Change, smooth_action, args),
        None => smooth_toggle.try_on(Trigger::Change, smooth_action),
    }
    .map_err(|_| inspector_error("smooth-binding"))?;
    let smooth_row = control_row(&format!("{ROOT}.object.smooth"), labels.smooth_shading, smooth_toggle.try_build().map_err(|_| inspector_error("smooth-input-build"))?);

    let object_rows = ui_node_list([name_row, smooth_row])?;
    let mesh = cached_mesh(object).map_err(|_| inspector_error("mesh"))?;
    let measured = operations::statistics(&mesh.halfedge, &Placement::default());
    let placed = operations::statistics(&mesh.halfedge, &Placement { position: object.transform.position, rotation: object.transform.rotation, scale: object.transform.scale });
    let transform = transform_fields(object, &measured, labels);
    let primitive = primitive_fields(&params, &object.id, labels);
    let facts: [(&'static str, semio_ui_locale::LabelText, String); 7] = [
        ("vertices", labels.vertices, placed.vertices.to_string()),
        ("edges", labels.edges, placed.edges.to_string()),
        ("faces", labels.faces, placed.faces.to_string()),
        ("triangles", labels.triangles, placed.triangles.to_string()),
        ("area", labels.surface_area, rounded(placed.area)),
        ("volume", labels.enclosed_volume, placed.volume.map_or_else(|| labels.open_surface.as_str().to_string(), rounded)),
        ("bounds", labels.bounds, format!("{} × {} × {}", rounded(f64::from(placed.max[0] - placed.min[0])), rounded(f64::from(placed.max[1] - placed.min[1])), rounded(f64::from(placed.max[2] - placed.min[2])))),
    ];
    let utility_params: [(&str, semio_ui_locale::LabelText, &str); 11] = [
        ("extrude", labels.extrude_distance, "extrudeDistance"),
        ("inset", labels.inset_amount, "insetAmount"),
        ("bevel", labels.bevel_amount, "bevelAmount"),
        ("bevel-segments", labels.bevel_segments, "bevelSegments"),
        ("loop-cuts", labels.loop_cuts, "loopCuts"),
        ("decimate", labels.decimate_ratio, "decimateRatio"),
        ("snap", labels.snap_grid, "snapGrid"),
        ("mirror", labels.mirror_axis, "mirrorAxis"),
        ("brush-size", labels.brush_size, "brushSize"),
        ("brush-opacity", labels.brush_opacity, "brushOpacity"),
        ("brush-hardness", labels.brush_hardness, "brushHardness"),
    ];
    PanelTreeBuilder::new(ROOT)?
        .section(format!("{ROOT}.object"), Some(ui_label(labels.object.as_str())?), true, object_rows)?
        .window_section(windows, &format!("{ROOT}.transform"), Some(ui_label(labels.transform.as_str())?), true, &transform, |(field, axis, label, value)| {
            number_field(&format!("transform.{field}.{axis}"), &format!("{} {}", label.as_str(), axis.to_uppercase()), rounded(*value), "setObjectTransform", &[("objectId", &object.id), ("field", *field), ("axis", *axis)])
        })?
        .window_section(windows, &format!("{ROOT}.primitive"), Some(ui_label(labels.primitive_parameters.as_str())?), true, &primitive, |(key, label, value)| {
            number_field(&format!("primitive.{key}"), label.as_str(), rounded(*value), "updatePrimitive", &[("field", *key)])
        })?
        .window_section(windows, &format!("{ROOT}.statistics"), Some(ui_label(labels.statistics.as_str())?), true, &facts, fact_row)?
        .window_section(windows, &format!("{ROOT}.utility-params"), Some(ui_label(labels.utility_params.as_str())?), true, &utility_params, |(id, label, key)| {
            inspector_utility_param_field(id, *label, key, &params)
        })?
        .build()
}
//#endregion 🔖️Render
