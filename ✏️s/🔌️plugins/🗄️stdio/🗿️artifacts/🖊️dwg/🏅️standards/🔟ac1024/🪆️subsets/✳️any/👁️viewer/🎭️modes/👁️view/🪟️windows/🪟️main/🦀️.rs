//! 🖼️ DWG viewer — the read-only canvas window over the shared [canvas](crate::viewer::dwg_ac1024::canvas): pan and zoom in the
//! host, host-side picking into the framework selection, layer and layout visibility as framework selections, and a panel of
//! measurements. This file imports nothing from the sibling editor module.

use crate::viewer::dwg_ac1024::canvas::picture::{self, DwgPicture};
use crate::viewer::dwg_ac1024::canvas::{self, DwgCanvasStyle};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{ActionId, Buildable, BuiltNode, Canvas2dFraming, Canvas2dScene, HasBase, HasChildren, PluginAssemblyError, SurfaceKind, UiAssemblyResult, UiMapBuilder, UiText, UiValue, WindowKindDefinition, WindowOptions};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::{dwg_notices, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;
use semio_ui_locale::{Locale, LocalizedLabel};

pub const WINDOW_KIND_ID: &str = "dwg-canvas";
pub const BODY_KEY: &str = WINDOW_KIND_ID;
pub const LAYERS_WINDOW_KIND_ID: &str = "dwg-view-layers";
/// 🕹️ Selected objects.
pub const OBJECT_DOMAIN: &str = "dwg-object";
/// 🙈️ Layers this viewer hides, kept as a framework selection.
pub const HIDDEN_DOMAIN: &str = "dwg-hidden-layer";
/// 🗺️ The shown layout, kept as a framework selection; empty is model space.
pub const SPACE_DOMAIN: &str = "dwg-space";
const ROW_LIMIT: usize = 128;

fn window(id: &str, en: &'static str, de: &'static str, kind: SurfaceKind, icon: &str, domains: &[&str]) -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: id.into(),
        label: LocalizedLabel::native(en, de),
        body_key: id.into(),
        surface_kind: kind,
        icon_id: icon.into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: domains.iter().map(|domain| semio_plugin::InteractionRef::new(*domain)).collect(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🧱️ The canvas and the layer window.
pub fn definitions() -> [WindowKindDefinition; 2] {
    [
        window(WINDOW_KIND_ID, "Drawing", "Zeichnung", SurfaceKind::Canvas2d, "square-dashed", &[OBJECT_DOMAIN, HIDDEN_DOMAIN, SPACE_DOMAIN]),
        window(LAYERS_WINDOW_KIND_ID, "Layers and Measures", "Layer und Masse", SurfaceKind::BlockList, "box", &[OBJECT_DOMAIN, HIDDEN_DOMAIN, SPACE_DOMAIN]),
    ]
}

fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::De => de,
        _ => en,
    }
}

/// 🎞️ Brings the picture of `window` up to date and hands it to `publish` with the spine. The host owns the camera of a
/// viewer, so every object is kept.
pub fn present<T>(window: &str, snapshot: &DwgSnapshot, space: u64, selection: &[u64], hidden: &[u64], peers: &[(u8, Vec<u64>)], publish: impl FnOnce(Canvas2dScene, &DwgPicture) -> T) -> UiAssemblyResult<T> {
    let scene = canvas::scene(snapshot, space);
    let head = format!("{{\"role\":\"meta\",\"utility\":\"select\",\"leftDragPans\":true,\"pickSelect\":true,\"localSelect\":true,\"pick\":{{\"domainId\":\"{OBJECT_DOMAIN}\",\"granularity\":\"object\"}}}}");
    let mut payload = Canvas2dScene::base(0.0, 0.0, 1.0, String::new());
    let mut overlay = String::new();
    for item in selection.iter().flat_map(|&handle| scene.items_of(handle)).filter(|item| !item.segments.is_empty()).take(192) {
        overlay.push_str(&format!(",{{\"id\":\"overlay-{}\",\"overlay\":true,\"segments\":{},\"stroke\":{{\"ink\":{{\"role\":\"accent\"}},\"color\":[0.2,0.6,1,1],\"width\":2,\"screenSpace\":true}}}}", item.handle, canvas::path(scene.origin(), &item.segments)));
    }
    for (index, (color, handles)) in peers.iter().enumerate() {
        let color = canvas::peer_color(*color);
        for (at, item) in handles.iter().flat_map(|&handle| scene.items_of(handle)).filter(|item| !item.segments.is_empty()).take(192).enumerate() {
            overlay.push_str(&format!(",{{\"id\":\"peer-{index}-{at}\",\"overlay\":true,\"segments\":{},\"stroke\":{{\"color\":[{},{},{},{}],\"width\":3,\"screenSpace\":true}}}}", canvas::path(scene.origin(), &item.segments), color[0], color[1], color[2], color[3]));
        }
    }
    payload.overlay_layers_json = Some(format!("[{}]", overlay.trim_start_matches(',')));
    payload.framing = canvas::bounds(&scene).map(|bounds| Canvas2dFraming { revision: canvas::framing_seed(snapshot, space, &scene), bounds: canvas::canvas_bounds(scene.origin(), bounds), padding: 32.0 });
    picture::with_picture(window, space, |picture| {
        picture.update(&scene, DwgCanvasStyle { dark: None, lineweights: true, zoom: 1.0, detail: true }, hidden, head, selection)?;
        Ok(publish(payload, picture))
    })
}

/// 🧾️ The whole canvas payload with its records inline.
#[cfg(test)]
pub(crate) fn scene_payload(snapshot: &DwgSnapshot, space: u64, selection: &[u64], hidden: &[u64], peers: &[(u8, Vec<u64>)]) -> Canvas2dScene {
    present("", snapshot, space, selection, hidden, peers, |mut payload, picture| {
        payload.layers_json = picture.manifest().inline();
        payload
    })
    .expect("picture admitted")
}

/// 🖼️ The canvas node.
pub fn render(snapshot: &DwgSnapshot, space: u64, selection: &[u64], hidden: &[u64], peers: &[(u8, Vec<u64>)], view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let window = view.window_id.clone().unwrap_or_default();
    present(&window, snapshot, space, selection, hidden, peers, |payload, picture| picture::surface(BODY_KEY, payload, picture, view, say(view.locale, "DWG drawing canvas", "DWG-Zeichenfläche"), None))?
}

fn failed(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "dwg viewer panel admission failed")
}

fn select_button(controller: &str, id: String, text: &str, domain: &str, handle: &str, merge: &str) -> UiAssemblyResult<BuiltNode> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| failed("dwg.view.args"))?;
    let targets = if handle.is_empty() { "[]".to_string() } else { format!("[{{\"granularity\":\"object\",\"id\":\"{handle}\"}}]") };
    for (key, value) in [("domainId", domain), ("targets", targets.as_str()), ("merge", merge), ("method", "pick")] {
        map.try_insert(key.to_string(), UiValue::Text(UiText::try_from_str(value).ok_or_else(|| failed("dwg.view.text"))?)).map_err(|_| failed("dwg.view.arg"))?;
    }
    let action = ActionId::try_v1(controller, semio_plugin::INTERACTION_SELECT_ACTION_ID).ok_or_else(|| failed("dwg.view.action"))?;
    ui::button(ui::Label(UiText::clipped(text))).try_id(id).map_err(|_| failed("dwg.view.id"))?
        .try_on_with(ui::Trigger::Activate, action, UiValue::Map(map.finish())).map_err(|_| failed("dwg.view.binding"))?
        .try_build().map_err(|_| failed("dwg.view.button"))
}

/// 📏️ Measurements of the selection: per object length, area, size and, for lines and circles, angle or radius; for two
/// objects the offsets and distance between their centres and the gap between their bounds.
pub fn measures(snapshot: &DwgSnapshot, space: u64, selection: &[u64], locale: Locale) -> Vec<String> {
    let scene = canvas::scene(snapshot, space);
    let shown = |value: f64| format!("{:.3}", value);
    let mut lines = Vec::new();
    for &handle in selection.iter().take(16) {
        let mut line = |en: &'static str, de: &'static str, value: String| lines.push(format!("{} #{handle:X}: {value}", say(locale, en, de)));
        if let Some(length) = scene.length(handle) { line("Length", "Länge", shown(length)); }
        if let Some(area) = scene.area(handle) { line("Area", "Fläche", shown(area)); }
        if let Some(bounds) = scene.bounds_of(&[handle]) { line("Size", "Grösse", format!("{} × {}", shown(bounds[2] - bounds[0]), shown(bounds[3] - bounds[1]))); }
        match snapshot.drawing.objects.iter().find(|object| object.handle == handle).and_then(|object| object.body.as_ref()) {
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(entity))) => line("Angle", "Winkel", format!("{}°", shown((entity.end[1] - entity.start[1]).atan2(entity.end[0] - entity.start[0]).to_degrees().rem_euclid(360.0)))),
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Circle(entity))) => line("Radius", "Radius", shown(entity.radius)),
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Arc(entity))) => line("Radius", "Radius", shown(entity.radius)),
            _ => {}
        }
    }
    if let [first, second] = selection {
        if let (Some(a), Some(b)) = (scene.bounds_of(&[*first]), scene.bounds_of(&[*second])) {
            let (dx, dy) = ((b[0] + b[2] - a[0] - a[2]) / 2.0, (b[1] + b[3] - a[1] - a[3]) / 2.0);
            lines.push(format!("{}: {}", say(locale, "Distance between centres", "Abstand der Mittelpunkte"), shown(dx.hypot(dy))));
            lines.push(format!("ΔX: {}  ΔY: {}", shown(dx), shown(dy)));
            let gap = |axis: usize| (a[axis] - b[axis + 2]).max(b[axis] - a[axis + 2]).max(0.0);
            lines.push(format!("{}: {}", say(locale, "Gap between bounds", "Abstand der Umrisse"), shown(gap(0).hypot(gap(1)))));
        }
    }
    lines
}

/// 🗂️ Layer visibility, sheets and measurements.
pub fn layers(controller: &str, snapshot: &DwgSnapshot, space: u64, selection: &[u64], hidden: &[u64], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut column = ui::column().try_id("dwg-view").map_err(|_| failed("dwg.view.root"))?;
    let mut next = 0usize;
    let mut id = || { next += 1; format!("dwg-view-{next}") };
    let note = |id: String, text: &str| ui::text(ui::Label(UiText::clipped(text))).try_id(id).map_err(|_| failed("dwg.view.id"))?.try_build().map_err(|_| failed("dwg.view.note"));
    let mut nodes = vec![select_button(controller, id(), say(locale, "Model", "Modell"), SPACE_DOMAIN, "", "replace")?];
    for object in &snapshot.drawing.objects {
        if let Some(DwgLogicalObjectBody::Layout(layout)) = object.body.as_ref() {
            if !layout.name.eq_ignore_ascii_case("model") { nodes.push(select_button(controller, id(), &layout.name, SPACE_DOMAIN, &object.handle.to_string(), "replace")?); }
        }
    }
    for object in snapshot.drawing.objects.iter().filter(|object| matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(_))))).take(ROW_LIMIT) {
        let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) = object.body.as_ref() else { continue };
        let verb = if hidden.contains(&object.handle) { say(locale, "Show layer", "Layer zeigen") } else { say(locale, "Hide layer", "Layer verbergen") };
        nodes.push(select_button(controller, id(), &format!("{verb} {}", layer.common.name), HIDDEN_DOMAIN, &object.handle.to_string(), "invertive")?);
    }
    for line in measures(snapshot, space, selection, locale) {
        nodes.push(note(id(), &line)?);
    }
    let kept = dwg_notices(&snapshot.drawing.objects).len();
    if kept > 0 { nodes.push(note(id(), &format!("⚠ {kept} {}", say(locale, "objects of this file are kept but not shown", "Objekte dieser Datei bleiben erhalten, werden aber nicht angezeigt")))?); }
    if selection.is_empty() { nodes.push(note(id(), say(locale, "Click objects to measure them.", "Objekte anklicken, um sie zu messen."))?); }
    for node in nodes {
        column = column.try_child(node).map_err(|_| failed("dwg.view.child"))?;
    }
    column.try_build().map_err(|_| failed("dwg.view.root"))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
