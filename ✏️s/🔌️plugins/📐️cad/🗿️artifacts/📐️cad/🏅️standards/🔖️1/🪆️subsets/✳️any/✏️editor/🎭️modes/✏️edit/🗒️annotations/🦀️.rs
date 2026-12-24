//! 🗒️ The persisted dimensions, notes and the construction plane of a pane, as the world viewport draws them and as the
//! panels and the window HUD name them.
//! @see [`CadAnnotation`](semio_s_artifact_cad_cad_model::snapshot::CadAnnotation)

use semio_s_artifact_cad_cad_interaction::annotations::{annotation_handles, annotation_shape, dragged, AnnotationShape};
use semio_s_artifact_cad_cad_interaction::scene::{add, CommitScene};
use semio_s_artifact_cad_cad_interaction::work_plane::{WorkPlane, WORLD_PLANE_IDS};
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::CadLabels;
use semio_s_artifact_cad_cad_kit::{cad_action, cad_active_plane, cad_pane_suffix, ui_value_map, ui_value_text, CadPlayRuntime, CadPlayView};
use semio_ui_contract as ui;
use semio_s_artifact_cad_cad_model::snapshot::{cad_material, CadAnnotation, CadConstructionPlane, CadLayer, CadPaneId};
use semio_framework_value::DslValue;
use semio_plugin::{ActionDescriptor, BuiltNode, PluginAssemblyError, UiAssemblyResult, WindowEngagement, WindowEngagementOption, World3dAnnotation, World3dMarker, World3dMarkerShape, World3dText, World3dTone};
use semio_ui_locale::Locale;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// 🔤️ How far a note's text stands off its anchor on screen, pixels.
const NOTE_OFFSET_PX: [f64; 2] = [16.0, -16.0];

/// 👁️ The offsets of annotations under the pointer, by annotation id: what a running drag shows and no document holds yet.
fn previews() -> &'static Mutex<HashMap<String, [f64; 3]>> {
    static PREVIEWS: OnceLock<Mutex<HashMap<String, [f64; 3]>>> = OnceLock::new();
    PREVIEWS.get_or_init(Default::default)
}

/// ✋️ Shows the annotation `id` with `offset` while it is dragged; `None` ends the preview.
pub fn preview_offset(id: &str, offset: Option<[f64; 3]>) {
    if let Ok(mut previews) = previews().lock() {
        match offset {
            Some(offset) => previews.insert(id.to_string(), offset),
            None => previews.remove(id),
        };
    }
}

fn previewed(annotation: &CadAnnotation) -> CadAnnotation {
    let offset = previews().lock().ok().and_then(|previews| previews.get(&annotation.id).copied());
    offset.map_or_else(|| annotation.clone(), |offset| CadAnnotation { offset, ..annotation.clone() })
}

/// 🗂️ The layer an annotation or plane names, where the document has it.
pub fn entry_layer<'a>(layers: &'a [CadLayer], id: &str) -> Option<&'a CadLayer> {
    layers.iter().find(|layer| layer.id == id)
}

/// 🖌️ The colour the marks of an entry on the layer `id` are painted in: the layer's own, else its material's.
pub fn layer_paint(layers: &[CadLayer], id: &str) -> Option<String> {
    let layer = entry_layer(layers, id)?;
    layer.color.clone().or_else(|| layer.material.as_deref().and_then(cad_material).map(|material| material.color.to_string()))
}

/// ✋️ The annotation `handle` (`cad-handle:<id>:<name>`) names, dragged `delta` metres, on the pane it belongs to.
pub fn dragged_annotation(envelope: &CadPlayView, handle: &str, delta: f64) -> Option<CadAnnotation> {
    let (id, name) = handle.strip_prefix("cad-handle:")?.rsplit_once(':')?;
    let row = envelope.document.annotations.iter().find(|row| row.id == id)?;
    if entry_layer(&envelope.document.layers, &row.layer).is_some_and(|layer| layer.locked || layer.hidden) {
        return None;
    }
    let pane = CadPaneId::all().into_iter().find(|pane| pane.model_definition_id() == row.model_definition_id)?;
    dragged(row, &annotation_shape(&pane_scene(envelope, pane), row)?, name, delta)
}

/// 🧲️ The bindings a world surface with annotation handles carries: a drag streams, releases and cancels, a click selects.
pub fn bind_handles(mut surface: BuiltNode, pane: CadPaneId) -> UiAssemblyResult<BuiltNode> {
    for (trigger, phase) in [(ui::Trigger::Delta, "stream"), (ui::Trigger::Commit, "commit"), (ui::Trigger::Abort, "abort"), (ui::Trigger::Activate, "select")] {
        let args = ui_value_map([("pane", ui_value_text(cad_pane_suffix(pane))?), ("phase", ui_value_text(phase)?)])?;
        let (action, args) = cad_action("dragAnnotation", Some(args))?;
        surface.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad annotation handle binding admission failed"))?;
    }
    Ok(surface)
}

/// 🌍️ What the pane's persisted annotations and active plane add to the viewport: annotation-lane entries and the
/// preview segments that tie a linear dimension to its second point.
#[derive(Default)]
pub struct PersistedMarks {
    pub annotations: Vec<World3dAnnotation>,
    pub witnesses: Vec<DslValue>,
    pub handles: Vec<World3dAnnotation>,
}

fn pane_scene(envelope: &CadPlayView, pane: CadPaneId) -> CommitScene {
    let composed = envelope.panes.pane(pane);
    CommitScene::new(composed.objects.clone(), composed.geometry(pane).cloned())
}

fn number(value: f64, unit: &str, precision: usize, locale: Locale) -> String {
    let digits = format!("{value:.precision$}");
    format!("{}{unit}", if locale == Locale::De { digits.replace('.', ",") } else { digits })
}

fn measured(shape: &AnnotationShape, locale: Locale) -> String {
    match shape {
        AnnotationShape::Dimension { value, .. } => number(*value, " m", 2, locale),
        AnnotationShape::Angle { value, .. } => number(value.to_degrees(), "°", 1, locale),
        AnnotationShape::Radius { value, .. } => format!("R {}", number(*value, " m", 2, locale)),
        AnnotationShape::Note { .. } => String::new(),
    }
}

/// 🏷️ The kind of an annotation in the viewer's words.
pub fn annotation_kind_label<'a>(kind: &str, labels: &'a CadLabels) -> &'a str {
    match kind {
        "linear" => labels.annotation_linear.as_str(),
        "aligned" => labels.annotation_aligned.as_str(),
        "angular" => labels.annotation_angular.as_str(),
        "radial" => labels.annotation_radial.as_str(),
        _ => labels.annotation_note.as_str(),
    }
}

/// 🔤️ What an annotation reads: its own text, else the value it measures now.
pub fn annotation_caption(envelope: &CadPlayView, annotation: &CadAnnotation, locale: Locale) -> String {
    if !annotation.text.trim().is_empty() {
        return annotation.text.clone();
    }
    CadPaneId::all()
        .into_iter()
        .find(|pane| pane.model_definition_id() == annotation.model_definition_id)
        .and_then(|pane| annotation_shape(&pane_scene(envelope, pane), annotation))
        .map_or_else(|| "–".to_string(), |shape| measured(&shape, locale))
}

/// 🏷️ The name of a world or named plane in the viewer's words.
pub fn plane_name(id: &str, planes: &[CadConstructionPlane], labels: &CadLabels) -> String {
    match id {
        "" | "world.xy" => labels.plane_world_xy.as_str().to_string(),
        "world.xz" => labels.plane_world_xz.as_str().to_string(),
        "world.yz" => labels.plane_world_yz.as_str().to_string(),
        _ => planes.iter().find(|plane| plane.id == id).map_or_else(|| labels.plane_world_xy.as_str().to_string(), |plane| plane.label.clone()),
    }
}

fn point_value(point: [f64; 3]) -> DslValue {
    DslValue::Array(point.into_iter().map(DslValue::float).collect())
}

/// 🖼️ The persisted marks of `pane`: every shown dimension and note of its model with its handles, and the origin of a
/// raised or tilted plane. A hidden layer hides its entries, a locked one takes their handles away.
pub fn persisted_marks(envelope: &CadPlayView, pane: CadPaneId) -> PersistedMarks {
    let mut marks = PersistedMarks::default();
    let layers = &envelope.document.layers;
    let rows: Vec<CadAnnotation> = envelope
        .document
        .annotations
        .iter()
        .filter(|row| row.model_definition_id == pane.model_definition_id() && !entry_layer(layers, &row.layer).is_some_and(|layer| layer.hidden))
        .map(previewed)
        .collect();
    let armed = envelope.runtime.engagement_session.as_ref().is_some_and(|session| session.pane == pane);
    if !rows.is_empty() {
        let scene = pane_scene(envelope, pane);
        for row in &rows {
            let Some(shape) = annotation_shape(&scene, row) else { continue };
            let words = |locale: Locale| if row.text.trim().is_empty() { measured(&shape, locale) } else { row.text.clone() };
            let text = World3dText::new(words(Locale::En), words(Locale::De));
            let key = format!("cad-annotation-{}", row.id);
            let selected = envelope.runtime.selected_node_ids.contains(&row.id);
            let tone = if selected { World3dTone::Primary } else { World3dTone::Neutral };
            let paint = if selected { None } else { layer_paint(layers, &row.layer) };
            if !armed && !entry_layer(layers, &row.layer).is_some_and(|layer| layer.locked) {
                marks.handles.extend(annotation_handles(&shape, selected).into_iter().map(|handle| {
                    World3dAnnotation::Marker(World3dMarker { id: format!("cad-handle:{}:{}", row.id, handle.name), position: handle.position, shape: if selected { World3dMarkerShape::Ring } else { World3dMarkerShape::Dot }, axis: Some(handle.axis), text: text.clone(), tone, color: paint.clone() })
                }));
            }
            let drawn = match shape {
                AnnotationShape::Dimension { from, to, offset, witness, .. } => {
                    if witness != to {
                        marks.witnesses.push(segment(witness, add(to, offset)));
                    }
                    World3dAnnotation::dimension(key, from, to, offset, text)
                }
                AnnotationShape::Angle { vertex, direction_a, direction_b, .. } => World3dAnnotation::angle(key, vertex, direction_a, direction_b, text),
                AnnotationShape::Radius { center, rim, offset, .. } => World3dAnnotation::dimension(key, center, rim, offset, text),
                AnnotationShape::Note { at } => World3dAnnotation::leader(key, at, NOTE_OFFSET_PX, text),
            };
            marks.annotations.push(drawn.with_tone(tone).with_color(paint));
        }
    }
    let plane: WorkPlane = cad_active_plane(&envelope.runtime, &envelope.document);
    if !plane.is_ground() {
        let held = envelope.document.construction_planes.iter().find(|row| row.id == envelope.runtime.active_plane_id);
        if !held.is_some_and(|row| entry_layer(layers, &row.layer).is_some_and(|layer| layer.hidden)) {
            let name = held.map_or_else(|| envelope.runtime.active_plane_id.replace("world.", "").to_uppercase(), |row| row.label.clone());
            marks.annotations.push(World3dAnnotation::Marker(World3dMarker { id: "cad-active-plane".into(), position: plane.origin, shape: World3dMarkerShape::Cross, axis: None, text: World3dText::new(name.clone(), name), tone: World3dTone::Info, color: held.and_then(|row| layer_paint(layers, &row.layer)) }));
        }
        marks.witnesses.extend(plane_grid(&plane));
    }
    marks
}

fn segment(from: [f64; 3], to: [f64; 3]) -> DslValue {
    DslValue::object([("kind".to_string(), DslValue::String("segment".into())), ("role".to_string(), DslValue::String("measure".into())), ("from".to_string(), point_value(from)), ("to".to_string(), point_value(to))])
}

/// ▦ How many grid lines run to either side of a construction plane's origin.
const GRID_HALF_LINES: i32 = 10;

/// ▦ The one-metre grid of a raised or tilted plane, drawn in place of the host's ground grid.
pub fn plane_grid(plane: &WorkPlane) -> Vec<DslValue> {
    let reach = f64::from(GRID_HALF_LINES);
    (-GRID_HALF_LINES..=GRID_HALF_LINES)
        .flat_map(|line| {
            let at = f64::from(line);
            [segment(plane.to_world([at, -reach, 0.0]), plane.to_world([at, reach, 0.0])), segment(plane.to_world([-reach, at, 0.0]), plane.to_world([reach, at, 0.0]))]
        })
        .collect()
}

/// 🧭️ The plane switcher of one world window: the world planes and every named plane, the active one pressed.
pub fn plane_options(runtime: &CadPlayRuntime, planes: &[CadConstructionPlane], layers: &[CadLayer], pane: CadPaneId, labels: &CadLabels) -> Vec<WindowEngagementOption> {
    WORLD_PLANE_IDS
        .into_iter()
        .chain(planes.iter().filter(|plane| !entry_layer(layers, &plane.layer).is_some_and(|layer| layer.hidden)).map(|plane| plane.id.as_str()))
        .map(|id| WindowEngagementOption {
            id: format!("cad-plane-{id}"),
            label: Some(plane_name(id, planes, labels)),
            icon_id: None,
            pressed: Some(runtime.active_plane_id == id || (runtime.active_plane_id.is_empty() && id == WORLD_PLANE_IDS[0])),
            disabled: None,
            action: Some(ActionDescriptor {
                controller_id: semio_s_artifact_cad_cad_kit::CAD_PLAY_APP_ID.into(),
                action: "setConstructionPlane".into(),
                args: Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string())), ("planeId".to_string(), DslValue::String(id.to_string()))])),
            }),
        })
        .collect()
}

/// 🪟️ `engagement` with the plane switcher of its window, offered while no tool runs.
pub fn with_plane_options(mut engagement: WindowEngagement, runtime: &CadPlayRuntime, planes: &[CadConstructionPlane], layers: &[CadLayer], pane: CadPaneId, labels: &CadLabels) -> WindowEngagement {
    if engagement.session_active != Some(true) {
        engagement.options.get_or_insert_with(Vec::new).extend(plane_options(runtime, planes, layers, pane, labels));
    }
    engagement
}
