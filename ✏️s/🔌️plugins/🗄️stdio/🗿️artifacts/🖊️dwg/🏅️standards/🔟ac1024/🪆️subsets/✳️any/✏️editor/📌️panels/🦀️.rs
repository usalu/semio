//! 📌️ DWG editor side windows: layers, properties of the selection and the drawing (layouts, blocks, information, notices).

use crate::editor::dwg_ac1024::interaction::{color_text, format_number, lineweight_text, linetype_text, SAVE_COPY_ACTION};
use crate::viewer::dwg_ac1024::canvas;
use crate::editor::dwg_ac1024::labels::{self, pick};
use crate::editor::dwg_ac1024::session::DwgSession;
use semio_plugin::plugin_app_close_prelude as ui;
use ui::HasStackLayout;
use semio_plugin::{ActionId, Buildable, BuiltNode, HasBase, HasChildren, PluginAssemblyError, SurfaceKind, UiAssemblyResult, UiMapBuilder, UiText, UiValue, WindowKindDefinition, WindowOptions};
use semio_s_artifact_stdio_dwg_scene::{aci, DwgScene, DwgSpace, DwgSvgOptions};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::{dwg_notices, DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgOpaqueReason};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgComplexColorValue, DwgLayerTableRecord, DwgTableRecordBody};
use semio_ui_locale::Locale;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const LAYERS_WINDOW_KIND_ID: &str = "dwg-layers";
pub const PROPERTIES_WINDOW_KIND_ID: &str = "dwg-properties";
pub const DRAWING_WINDOW_KIND_ID: &str = "dwg-drawing";
/// 🧮️ A window body holds 128 nodes, so every list is paged or cut short.
const ROW_LIMIT: usize = 8;
const LAYER_PAGE: usize = 11;
const LAYOUT_LIMIT: usize = 6;
const BLOCK_LIMIT: usize = 5;
const TAB_LIMIT: usize = 12;
const CHOICE_LIMIT: usize = 32;
const PREVIEW_LIMIT: usize = 5;

fn panel(id: &str, en: &'static str, de: &'static str, icon: &str) -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: id.into(),
        label: semio_ui_locale::LocalizedLabel::native(en, de),
        body_key: id.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: icon.into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🪟️ The three side windows.
pub fn definitions() -> [WindowKindDefinition; 3] {
    [panel(LAYERS_WINDOW_KIND_ID, "Layers", "Layer", "box"), panel(PROPERTIES_WINDOW_KIND_ID, "Properties", "Eigenschaften", "settings"), panel(DRAWING_WINDOW_KIND_ID, "Sheets and Blocks", "Blätter und Blöcke", "square")]
}

fn failed(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "dwg panel admission failed")
}

fn text_of(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| failed("dwg.panel.text"))
}

/// 🧱️ One flat column of panel controls with unique ids.
struct Column {
    controller: &'static str,
    nodes: Vec<BuiltNode>,
    prefix: &'static str,
    next: usize,
}

impl Column {
    fn new(controller: &'static str, prefix: &'static str) -> UiAssemblyResult<Self> {
        Ok(Self { controller, nodes: Vec::new(), prefix, next: 0 })
    }

    fn id(&mut self) -> String {
        self.next += 1;
        format!("{}-{}", self.prefix, self.next)
    }

    fn push(&mut self, node: BuiltNode) -> UiAssemblyResult<()> {
        self.nodes.push(node);
        Ok(())
    }

    fn heading(&mut self, text: &str) -> UiAssemblyResult<()> {
        let node = ui::heading(ui::Label(UiText::clipped(text)), 2).try_id(self.id()).map_err(|_| failed("dwg.panel.id"))?.try_build().map_err(|_| failed("dwg.panel.heading"))?;
        self.push(node)
    }

    fn note(&mut self, text: &str) -> UiAssemblyResult<()> {
        let node = ui::text(ui::Label(UiText::clipped(text))).try_id(self.id()).map_err(|_| failed("dwg.panel.id"))?.try_build().map_err(|_| failed("dwg.panel.note"))?;
        self.push(node)
    }

    fn arguments(args: &[(&str, &str)]) -> UiAssemblyResult<UiValue> {
        let mut map = UiMapBuilder::try_new().ok_or_else(|| failed("dwg.panel.args"))?;
        for (key, value) in args {
            map.try_insert((*key).to_string(), UiValue::Text(text_of(value)?)).map_err(|_| failed("dwg.panel.arg"))?;
        }
        Ok(UiValue::Map(map.finish()))
    }

    fn action(&self, name: &str) -> UiAssemblyResult<ActionId> {
        ActionId::try_v1(self.controller, name).ok_or_else(|| failed("dwg.panel.action"))
    }

    fn button(&mut self, text: &str, action: &str, args: &[(&str, &str)]) -> UiAssemblyResult<()> {
        let (id, target) = (self.id(), self.action(action)?);
        let node = ui::button(ui::Label(UiText::clipped(text))).try_id(id).map_err(|_| failed("dwg.panel.id"))?
            .try_on_with(ui::Trigger::Activate, target, Self::arguments(args)?).map_err(|_| failed("dwg.panel.binding"))?
            .try_build().map_err(|_| failed("dwg.panel.button"))?;
        self.push(node)
    }

    /// ⌨️ A labelled entry whose committed text reaches `action` as `value`.
    fn input(&mut self, text: &str, value: &str, action: &str, args: &[(&str, &str)]) -> UiAssemblyResult<()> {
        let (id, target) = (self.id(), self.action(action)?);
        let node = ui::input(ui::InputKind::Text).value(text_of(value)?).commit(text_of("blur")?).try_label(text).map_err(|_| failed("dwg.panel.label"))?.try_id(id).map_err(|_| failed("dwg.panel.id"))?
            .try_on_with(ui::Trigger::Commit, target, Self::arguments(args)?).map_err(|_| failed("dwg.panel.binding"))?
            .try_build().map_err(|_| failed("dwg.panel.input"))?;
        self.push(node)
    }

    /// 🔘️ A button drawn as `icon` alone whose accessible name is `name`.
    fn icon(&mut self, icon: &str, name: &str, action: &str, args: &[(&str, &str)]) -> UiAssemblyResult<()> {
        let (id, target) = (self.id(), self.action(action)?);
        let node = ui::button(ui::Label(UiText::clipped(""))).icon(UiText::clipped(icon)).try_label(name).map_err(|_| failed("dwg.panel.label"))?.try_id(id).map_err(|_| failed("dwg.panel.id"))?
            .try_on_with(ui::Trigger::Activate, target, Self::arguments(args)?).map_err(|_| failed("dwg.panel.binding"))?
            .try_build().map_err(|_| failed("dwg.panel.button"))?;
        self.push(node)
    }

    /// 🎨️ A colour swatch that opens the colour picker; a picked colour reaches `action` as `value`.
    fn swatch(&mut self, name: &str, value: &str, action: &str, args: &[(&str, &str)]) -> UiAssemblyResult<()> {
        let (id, target) = (self.id(), self.action(action)?);
        let node = ui::input(ui::InputKind::Color).value(text_of(value)?).commit(text_of("blur")?).try_label(name).map_err(|_| failed("dwg.panel.label"))?.try_id(id).map_err(|_| failed("dwg.panel.id"))?
            .try_on_with(ui::Trigger::Commit, target, Self::arguments(args)?).map_err(|_| failed("dwg.panel.binding"))?
            .try_build().map_err(|_| failed("dwg.panel.input"))?;
        self.push(node)
    }

    /// 🔽️ A labelled choice whose picked entry reaches `action` as `value`; no entry is shown as picked for mixed values.
    fn choice(&mut self, name: &str, value: &str, choices: &[(String, String)], action: &str, args: &[(&str, &str)], locale: Locale) -> UiAssemblyResult<()> {
        let (id, target) = (self.id(), self.action(action)?);
        let known = choices.iter().any(|(choice, _)| choice == value);
        let mut select = ui::select(text_of(if known { value } else { "" })?).try_id(id).map_err(|_| failed("dwg.panel.id"))?.try_label(name).map_err(|_| failed("dwg.panel.label"))?;
        if !known { select = select.placeholder(ui::Label(UiText::clipped(if value.is_empty() { name } else { pick(locale, "*varies*", "*verschieden*") }))); }
        for (choice, label) in choices.iter().take(CHOICE_LIMIT) {
            select = select.try_item(text_of(choice)?, ui::Label(UiText::clipped(label))).map_err(|_| failed("dwg.panel.item"))?;
        }
        let node = select.try_on_with(ui::Trigger::Change, target, Self::arguments(args)?).map_err(|_| failed("dwg.panel.binding"))?.try_build().map_err(|_| failed("dwg.panel.select"))?;
        self.push(node)
    }

    fn group(&mut self, fill: impl FnOnce(&mut Column) -> UiAssemblyResult<()>) -> UiAssemblyResult<()> {
        let id = self.id();
        let mut group = Column { controller: self.controller, nodes: Vec::new(), prefix: self.prefix, next: self.next };
        fill(&mut group)?;
        self.next = group.next;
        let mut row = ui::row().try_id(&id).map_err(|_| failed("dwg.panel.id"))?;
        for node in group.nodes {
            row = row.try_child(node).map_err(|_| failed("dwg.panel.child"))?;
        }
        let node = row.try_build().map_err(|_| failed("dwg.panel.row"))?;
        self.push(node)
    }

    fn row(self) -> UiAssemblyResult<BuiltNode> {
        let mut row = ui::row().wrap(true).try_id(self.prefix).map_err(|_| failed("dwg.panel.root"))?;
        for node in self.nodes {
            row = row.try_child(node).map_err(|_| failed("dwg.panel.child"))?;
        }
        row.try_build().map_err(|_| failed("dwg.panel.root"))
    }

    fn finish(self) -> UiAssemblyResult<BuiltNode> {
        let mut column = ui::column().try_id(self.prefix).map_err(|_| failed("dwg.panel.root"))?;
        for node in self.nodes {
            column = column.try_child(node).map_err(|_| failed("dwg.panel.child"))?;
        }
        column.try_build().map_err(|_| failed("dwg.panel.root"))
    }
}

/// 🗂️ Every layer record of a drawing.
pub fn layer_records(snapshot: &DwgSnapshot) -> impl Iterator<Item = (u64, &DwgLayerTableRecord)> {
    snapshot.drawing.objects.iter().filter_map(layer_of)
}

fn layer_of(object: &DwgLogicalObject) -> Option<(u64, &DwgLayerTableRecord)> {
    match object.body.as_ref() {
        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) => Some((object.handle, layer)),
        _ => None,
    }
}

/// 📇️ What the side windows look up in a drawing, built once per content revision so that a repaint does no work proportional
/// to the drawing.
pub struct DwgIndex {
    rows: HashMap<u64, u32>,
    layers: Vec<u32>,
    pub layouts: Vec<(u64, String)>,
    pub blocks: Vec<(u64, String, usize)>,
    pub opaque: Vec<(u64, String, DwgOpaqueReason)>,
}

impl DwgIndex {
    fn new(snapshot: &DwgSnapshot) -> Self {
        let objects = &snapshot.drawing.objects;
        Self {
            rows: objects.iter().enumerate().map(|(row, object)| (object.handle, row as u32)).collect(),
            layers: objects.iter().enumerate().filter(|(_, object)| matches!(object.body, Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(_))))).map(|(row, _)| row as u32).collect(),
            layouts: layouts(snapshot),
            blocks: blocks(snapshot),
            opaque: dwg_notices(objects).into_iter().map(|notice| (notice.handle, notice.class_name, notice.reason)).collect(),
        }
    }

    pub fn object<'a>(&self, snapshot: &'a DwgSnapshot, handle: u64) -> Option<&'a DwgLogicalObject> {
        snapshot.drawing.objects.get(*self.rows.get(&handle)? as usize).filter(|object| object.handle == handle)
    }

    pub fn layers<'a>(&'a self, snapshot: &'a DwgSnapshot) -> impl Iterator<Item = (u64, &'a DwgLayerTableRecord)> + 'a {
        self.layers.iter().filter_map(|&row| snapshot.drawing.objects.get(row as usize)).filter_map(layer_of)
    }

    pub fn layer<'a>(&self, snapshot: &'a DwgSnapshot, handle: u64) -> Option<&'a DwgLayerTableRecord> {
        self.object(snapshot, handle).and_then(layer_of).map(|(_, layer)| layer)
    }
}

thread_local! {
    static INDEX: RefCell<Option<([u8; 32], usize, Rc<DwgIndex>)>> = const { RefCell::new(None) };
    static PREVIEWS: RefCell<HashMap<u64, (Vec<DwgLogicalObject>, String)>> = RefCell::new(HashMap::new());
}

/// 🗂️ The index of `snapshot`, reused while the pinned content revision is the same.
pub fn index(snapshot: &DwgSnapshot) -> Rc<DwgIndex> {
    let Some(revision) = canvas::revision() else { return Rc::new(DwgIndex::new(snapshot)) };
    let count = snapshot.drawing.objects.len();
    INDEX.with(|cell| {
        let mut held = cell.borrow_mut();
        if let Some((kept, objects, index)) = held.as_ref() {
            if *kept == revision && *objects == count { return index.clone(); }
        }
        let index = Rc::new(DwgIndex::new(snapshot));
        *held = Some((revision, count, index.clone()));
        index
    })
}

/// 🎨️ The colour of a layer as `#rrggbb`.
pub fn layer_hex(layer: &DwgLayerTableRecord) -> String {
    let [red, green, blue] = match layer.color.value {
        DwgComplexColorValue::ByColor { red, green, blue } => [red, green, blue],
        DwgComplexColorValue::ByAci { index } => aci(index),
        _ => aci(layer.color.index),
    };
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// 🗂️ The layer list: filter, pages, one row of swatch and icon switches per layer, and the fields of the opened layer.
pub fn layers(controller: &'static str, snapshot: &DwgSnapshot, session: &DwgSession, selection: &[u64], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut column = Column::new(controller, "dwg-layers")?;
    column.heading(pick(locale, "Layers", "Layer"))?;
    column.input(pick(locale, "New layer name", "Name des neuen Layers"), "", "add-layer", &[])?;
    let filter = session.options.layer_filter.to_lowercase();
    column.input(pick(locale, "Filter layers", "Layer filtern"), &session.options.layer_filter, "set-tool-option", &[("name", "layerFilter")])?;
    let current = snapshot.header.relations.current_layer;
    let index = index(snapshot);
    let zero = index.layers(snapshot).find(|(_, layer)| layer.common.name == "0").map(|(handle, _)| handle.to_string()).unwrap_or_default();
    let matching: Vec<(u64, &DwgLayerTableRecord)> = index.layers(snapshot).filter(|(_, layer)| filter.is_empty() || layer.common.name.to_lowercase().contains(&filter)).collect();
    let pages = matching.len().div_ceil(LAYER_PAGE).max(1);
    let page = (session.options.layer_page as usize).min(pages - 1);
    if pages > 1 {
        column.group(|row| {
            row.icon("chevron-left", pick(locale, "Previous layers", "Vorherige Layer"), "set-tool-option", &[("name", "layerPage"), ("value", &page.saturating_sub(1).to_string())])?;
            row.note(&format!("{} / {pages}", page + 1))?;
            row.icon("chevron-right", pick(locale, "Next layers", "Nächste Layer"), "set-tool-option", &[("name", "layerPage"), ("value", &(page + 1).min(pages - 1).to_string())])
        })?;
    }
    if matching.is_empty() { column.note(pick(locale, "No layer matches.", "Kein Layer passt."))?; }
    for &(handle, layer) in matching.iter().skip(page * LAYER_PAGE).take(LAYER_PAGE) {
        let id = handle.to_string();
        let id = id.as_str();
        let name = layer.common.name.as_str();
        let named = |en: &str, de: &str| format!("{} {name}", if locale == Locale::De { de } else { en });
        let toggle = |on: bool| if on { "true" } else { "false" };
        column.group(|row| {
            row.button(&if handle == current { format!("● {name}") } else { name.to_string() }, "set-tool-option", &[("name", "layerOpen"), ("value", id)])?;
            row.swatch(&named("Colour of", "Farbe von"), &layer_hex(layer), "set-layer-color", &[("layer", id)])?;
            row.icon(if layer.off { "eye-off" } else { "eye" }, &if layer.off { named("Switch on", "Einschalten:") } else { named("Switch off", "Ausschalten:") }, "toggle-layer-on", &[("layer", id), ("value", toggle(layer.off))])?;
            row.icon(if layer.frozen { "snowflake" } else { "sun" }, &if layer.frozen { named("Thaw", "Tauen:") } else { named("Freeze", "Frieren:") }, "toggle-layer-frozen", &[("layer", id), ("value", toggle(!layer.frozen))])?;
            row.icon(if layer.locked { "lock" } else { "lock-open" }, &if layer.locked { named("Unlock", "Entsperren:") } else { named("Lock", "Sperren:") }, "toggle-layer-locked", &[("layer", id), ("value", toggle(!layer.locked))])?;
            row.icon(if layer.plottable { "printer" } else { "x" }, &if layer.plottable { named("Do not plot", "Nicht plotten:") } else { named("Plot", "Plotten:") }, "toggle-layer-plottable", &[("layer", id), ("value", toggle(!layer.plottable))])?;
            row.icon(if handle == current { "check" } else { "circle-dot" }, &named("Make current:", "Aktuell setzen:"), "set-current-layer", &[("layer", id)])
        })?;
        if session.options.layer_open == handle {
            column.input(&named("Name of", "Name von"), name, "rename-layer", &[("layer", id)])?;
            column.input(&named("Colour (ACI, #rrggbb) of", "Farbe (ACI, #rrggbb) von"), &layer_hex(layer), "set-layer-color", &[("layer", id)])?;
            column.input(&named("Lineweight (mm) of", "Linienstärke (mm) von"), &lineweight_text(layer.lineweight), "set-layer-lineweight", &[("layer", id)])?;
            if !selection.is_empty() { column.button(pick(locale, "Move selection here", "Auswahl hierher legen"), "set-selection-layer", &[("layer", id)])?; }
            if name != "0" && handle != current { column.button(pick(locale, "Delete layer", "Layer löschen"), "delete-layer", &[("layer", id), ("moveTo", zero.as_str())])?; }
        }
    }
    column.finish()
}

fn color_choices(locale: Locale) -> Vec<(String, String)> {
    [("bylayer", "By layer", "Von Layer"), ("byblock", "By block", "Von Block"), ("1", "Red", "Rot"), ("2", "Yellow", "Gelb"), ("3", "Green", "Grün"), ("4", "Cyan", "Cyan"), ("5", "Blue", "Blau"), ("6", "Magenta", "Magenta"), ("7", "White or black", "Weiß oder Schwarz")]
        .into_iter().map(|(value, en, de)| (value.to_string(), pick(locale, en, de).to_string())).collect()
}

fn lineweight_choices(locale: Locale) -> Vec<(String, String)> {
    let mut choices: Vec<(String, String)> = [("bylayer", "By layer", "Von Layer"), ("byblock", "By block", "Von Block"), ("default", "Default", "Standard")].into_iter().map(|(value, en, de)| (value.to_string(), pick(locale, en, de).to_string())).collect();
    choices.extend((0..24).map(lineweight_text).map(|value| (value.clone(), format!("{value} mm"))));
    choices
}

/// 🗂️ Handles and names of the table records `pick_name` selects.
fn records(snapshot: &DwgSnapshot, pick_name: impl Fn(&DwgTableRecordBody) -> Option<&str>) -> Vec<(String, String)> {
    snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref()? {
        DwgLogicalObjectBody::TableRecord(body) => pick_name(body).map(|name| (object.handle.to_string(), name.to_string())),
        _ => None,
    }).collect()
}

fn linetype_choices(snapshot: &DwgSnapshot, locale: Locale) -> Vec<(String, String)> {
    let mut choices: Vec<(String, String)> = [("bylayer", "By layer", "Von Layer"), ("byblock", "By block", "Von Block"), ("continuous", "Continuous", "Durchgezogen")].into_iter().map(|(value, en, de)| (value.to_string(), pick(locale, en, de).to_string())).collect();
    choices.extend(records(snapshot, |body| match body {
        DwgTableRecordBody::Linetype(value) if !["bylayer", "byblock", "continuous"].contains(&value.common.name.to_ascii_lowercase().as_str()) => Some(value.common.name.as_str()),
        _ => None,
    }));
    choices
}

/// 🧾️ The typed geometry fields of one entity: property id, English, German, shown value.
pub fn geometry_fields(body: &DwgEntityBody) -> Vec<(&'static str, &'static str, &'static str, String)> {
    let point = |values: &[f64]| format!("{},{}", format_number(values.first().copied().unwrap_or(0.0)), format_number(values.get(1).copied().unwrap_or(0.0)));
    let number = format_number;
    let degrees = |radians: f64| format_number(radians.to_degrees());
    match body {
        DwgEntityBody::Line(line) => vec![("start", "Start", "Anfang", point(&line.start)), ("end", "End", "Ende", point(&line.end))],
        DwgEntityBody::Circle(circle) => vec![("center", "Centre", "Mittelpunkt", point(&circle.center)), ("radius", "Radius", "Radius", number(circle.radius))],
        DwgEntityBody::Arc(arc) => vec![("center", "Centre", "Mittelpunkt", point(&arc.center)), ("radius", "Radius", "Radius", number(arc.radius)), ("startAngle", "Start angle", "Startwinkel", degrees(arc.start_angle)), ("endAngle", "End angle", "Endwinkel", degrees(arc.end_angle))],
        DwgEntityBody::Ellipse(ellipse) => vec![("center", "Centre", "Mittelpunkt", point(&ellipse.center)), ("majorAxis", "Major axis", "Hauptachse", point(&ellipse.major_axis)), ("axisRatio", "Axis ratio", "Achsenverhältnis", number(ellipse.axis_ratio))],
        DwgEntityBody::Text(text) => vec![("value", "Text", "Text", text.value.clone()), ("position", "Position", "Position", point(&text.insertion)), ("height", "Height", "Höhe", number(text.height)), ("rotation", "Rotation", "Drehung", degrees(text.rotation)), ("widthFactor", "Width factor", "Breitenfaktor", number(text.width_factor))],
        DwgEntityBody::Insert(insert) => vec![("position", "Position", "Position", point(&insert.insertion)), ("scale", "Scale", "Skalierung", point(&insert.scale)), ("rotation", "Rotation", "Drehung", degrees(insert.rotation))],
        DwgEntityBody::LwPolyline(polyline) => vec![("closed", "Closed", "Geschlossen", polyline.closed.to_string()), ("constantWidth", "Width", "Breite", number(polyline.constant_width.unwrap_or(0.0))), ("elevation", "Elevation", "Erhebung", number(polyline.elevation))],
        _ => Vec::new(),
    }
}

/// ♊️ One shown value of several, `*varies*` when they differ.
pub fn mixed(values: impl IntoIterator<Item = String>, locale: Locale) -> String {
    let mut values = values.into_iter();
    let Some(first) = values.next() else { return String::new() };
    if values.all(|value| value == first) { first } else { pick(locale, "*varies*", "*verschieden*").into() }
}

fn entity<'a>(snapshot: &'a DwgSnapshot, index: &DwgIndex, handle: u64) -> Option<(&'a DwgLogicalObject, &'a DwgEntityBody)> {
    index.object(snapshot, handle).and_then(|object| match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Entity(body)) => Some((object, body)),
        _ => None,
    })
}

/// 📋️ Colour, linetype, lineweight and geometry of the selection (current or mixed values), what new objects get, and the
/// options of the armed tool.
pub fn properties(controller: &'static str, snapshot: &DwgSnapshot, session: &DwgSession, selection: &[u64], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut column = Column::new(controller, "dwg-properties")?;
    column.heading(pick(locale, "Properties", "Eigenschaften"))?;
    let notice = labels::notice(locale, &session.notice, session.notice_count);
    if !notice.is_empty() { column.note(&notice)?; }
    let index = index(snapshot);
    let chosen: Vec<_> = selection.iter().take(128).filter_map(|&handle| entity(snapshot, &index, handle)).collect();
    if chosen.is_empty() {
        column.note(pick(locale, "Select objects on the canvas.", "Objekte auf der Zeichenfläche auswählen."))?;
    } else {
        column.note(&format!("{}: {}", pick(locale, "Selected objects", "Ausgewählte Objekte"), selection.len()))?;
        column.note(&format!("{}: {}", pick(locale, "Kind", "Art"), mixed(chosen.iter().map(|(object, _)| labels::kind(locale, &object.class_name)), locale)))?;
        let layer_name = |handle: u64| index.layer(snapshot, handle).map_or_else(String::new, |layer| layer.common.name.clone());
        column.note(&format!("{}: {}", pick(locale, "Layer", "Layer"), mixed(chosen.iter().map(|(_, body)| layer_name(body.common().layer_handle)), locale)))?;
        let color = mixed(chosen.iter().map(|(_, body)| color_text(&body.common().color)), locale);
        column.input(pick(locale, "Colour (ACI, #rrggbb, bylayer)", "Farbe (ACI, #rrggbb, bylayer)"), &color, "set-selection-color", &[])?;
        column.choice(pick(locale, "Index colour", "Indexfarbe"), &color, &color_choices(locale), "set-selection-color", &[], locale)?;
        column.swatch(pick(locale, "True colour", "Echtfarbe"), if color.starts_with('#') { &color } else { "#000000" }, "set-selection-color", &[])?;
        let linetype = mixed(chosen.iter().map(|(_, body)| linetype_text(body.common())), locale);
        column.choice(pick(locale, "Linetype", "Linientyp"), &linetype, &linetype_choices(snapshot, locale), "set-selection-linetype", &[], locale)?;
        column.input(pick(locale, "Linetype scale", "Linientypfaktor"), &mixed(chosen.iter().map(|(_, body)| format_number(body.common().linetype_scale)), locale), "set-selection-linetype-scale", &[])?;
        column.choice(pick(locale, "Lineweight", "Linienstärke"), &mixed(chosen.iter().map(|(_, body)| lineweight_text(body.common().lineweight)), locale), &lineweight_choices(locale), "set-selection-lineweight", &[], locale)?;
        let fields: Vec<_> = chosen.iter().map(|(_, body)| geometry_fields(body)).collect();
        let first = fields.first().cloned().unwrap_or_default();
        if fields.iter().all(|other| other.len() == first.len() && other.iter().zip(&first).all(|(a, b)| a.0 == b.0)) {
            for (at, (property, en, de, _)) in first.iter().enumerate() {
                column.input(pick(locale, en, de), &mixed(fields.iter().map(|fields| fields[at].3.clone()), locale), "set-selection-property", &[("property", property)])?;
            }
        }
        for row in [
            [("duplicate-selection", "Duplicate", "Duplizieren"), ("explode-selection", "Explode", "Auflösen"), ("join-selection", "Join", "Verbinden"), ("erase-selection", "Delete", "Löschen")],
            [("select-similar", "Select similar", "Ähnliche auswählen"), ("bring-to-front", "To front", "Nach vorne"), ("send-to-back", "To back", "Nach hinten"), ("array-rectangular", "Array", "Anordnung")],
            [("hide-selection", "Hide", "Ausblenden"), ("isolate-selection", "Isolate", "Isolieren"), ("show-all-hidden", "Show hidden", "Einblenden"), ("array-polar", "Polar array", "Runde Anordnung")],
        ] {
            column.group(|group| row.iter().try_for_each(|&(action, en, de)| group.button(pick(locale, en, de), action, &[])))?;
        }
        column.input(pick(locale, "Name of a new block", "Name eines neuen Blocks"), "", "create-block", &[])?;
    }
    if chosen.is_empty() {
        column.button(pick(locale, "Show hidden", "Ausgeblendete einblenden"), "show-all-hidden", &[])?;
        column.heading(pick(locale, "New objects", "Neue Objekte"))?;
        let or = |value: &str| if value.is_empty() { "bylayer".to_string() } else { value.to_string() };
        column.input(pick(locale, "Current colour (ACI, #rrggbb, bylayer)", "Aktuelle Farbe (ACI, #rrggbb, bylayer)"), &or(&session.current_color), "set-current-color", &[])?;
        column.choice(pick(locale, "Current linetype", "Aktueller Linientyp"), &or(&session.current_linetype), &linetype_choices(snapshot, locale), "set-current-linetype", &[], locale)?;
        column.choice(pick(locale, "Current lineweight", "Aktuelle Linienstärke"), &or(&session.current_lineweight), &lineweight_choices(locale), "set-current-lineweight", &[], locale)?;
        let styles = records(snapshot, |body| match body {
            DwgTableRecordBody::DimensionStyle(value) => Some(value.common.name.as_str()),
            _ => None,
        });
        let style = if session.dimension_style == 0 { snapshot.header.relations.dimension_style } else { session.dimension_style };
        column.choice(pick(locale, "Dimension style", "Bemaßungsstil"), &style.to_string(), &styles, "set-dimension-style", &[], locale)?;
        column.input(pick(locale, "Dimension text (empty measures)", "Bemaßungstext (leer misst)"), &session.dimension_text, "set-dimension-text", &[])?;
    } else if let Some(text) = chosen.iter().map(|(_, body)| crate::editor::dwg_ac1024::interaction::dimension_text(body)).collect::<Option<Vec<_>>>() {
        column.input(pick(locale, "Text override", "Textersetzung"), &mixed(text, locale), "set-selection-property", &[("property", "textOverride")])?;
    }
    tool_options(&mut column, snapshot, session, locale)?;
    column.finish()
}

/// 🎚️ The options of the armed tool.
fn tool_options(column: &mut Column, snapshot: &DwgSnapshot, session: &DwgSession, locale: Locale) -> UiAssemblyResult<()> {
    let options = &session.options;
    let number = format_number;
    let tool = session.tool();
    let fields: Vec<(&str, &'static str, &'static str, String)> = match tool {
        "polygon" => vec![("sides", "Polygon sides", "Polygonseiten", options.sides.to_string())],
        "fillet" => vec![("radius", "Fillet radius", "Abrundungsradius", number(options.radius))],
        "offset" => vec![("distance", "Offset distance", "Versatzabstand", number(options.distance))],
        "chamfer" => vec![("distance", "First chamfer distance", "Erster Fasenabstand", number(options.distance)), ("distance2", "Second chamfer distance (0 = same)", "Zweiter Fasenabstand (0 = gleich)", number(options.distance2))],
        "text" | "mtext" => vec![("height", "Text height", "Texthöhe", number(options.height))],
        "hatch" => vec![("hatchAngle", "Hatch angle (degrees)", "Schraffurwinkel (Grad)", number(options.hatch_angle)), ("hatchSpacing", "Hatch spacing", "Schraffurabstand", number(options.hatch_spacing))],
        "circle" if options.circle_mode == "ttr" => vec![("circleRadius", "Circle radius", "Kreisradius", number(options.circle_radius))],
        "insert" => vec![("insertScale", "Scale", "Skalierung", number(options.insert_scale)), ("insertRotation", "Rotation (degrees)", "Drehung (Grad)", number(options.insert_rotation))],
        "select" => vec![("rows", "Array rows", "Zeilen der Anordnung", options.rows.to_string()), ("columns", "Array columns", "Spalten der Anordnung", options.columns.to_string()), ("rowSpacing", "Row spacing", "Zeilenabstand", number(options.row_spacing)), ("columnSpacing", "Column spacing", "Spaltenabstand", number(options.column_spacing)), ("count", "Items around", "Anzahl ringsum", options.count.to_string()), ("angle", "Angle to fill (degrees)", "Zu füllender Winkel (Grad)", number(options.angle))],
        _ => Vec::new(),
    };
    let modes: &[(&str, &str, &str, &'static str, &'static str, bool)] = &[
        ("circle", "circleMode", "", "Centre, radius", "Zentrum, Radius", options.circle_mode.is_empty()),
        ("circle", "circleMode", "2p", "2 points", "2 Punkte", options.circle_mode == "2p"),
        ("circle", "circleMode", "3p", "3 points", "3 Punkte", options.circle_mode == "3p"),
        ("circle", "circleMode", "ttr", "Tangent, tangent, radius", "Tangente, Tangente, Radius", options.circle_mode == "ttr"),
        ("arc", "arcMode", "", "3 points", "3 Punkte", options.arc_mode.is_empty()),
        ("arc", "arcMode", "sce", "Start, centre, end", "Start, Zentrum, Ende", options.arc_mode == "sce"),
        ("ellipse", "ellipseArc", "false", "Ellipse", "Ellipse", !options.ellipse_arc),
        ("ellipse", "ellipseArc", "true", "Elliptical arc", "Ellipsenbogen", options.ellipse_arc),
        ("hatch", "hatchPatterned", "false", "Solid", "Gefüllt", !options.hatch_patterned),
        ("hatch", "hatchPatterned", "true", "Pattern", "Muster", options.hatch_patterned),
        ("mirror", "eraseSource", "false", "Keep source", "Original behalten", !options.erase_source),
        ("mirror", "eraseSource", "true", "Delete source", "Original löschen", options.erase_source),
    ];
    let has_modes = modes.iter().any(|mode| mode.0 == tool);
    if fields.is_empty() && !has_modes && tool != "polyline" { return Ok(()); }
    column.heading(pick(locale, "Tool options", "Werkzeugoptionen"))?;
    if has_modes {
        column.group(|row| modes.iter().filter(|mode| mode.0 == tool).try_for_each(|&(_, name, value, en, de, active)| {
            let label = pick(locale, en, de);
            row.button(&if active { format!("● {label}") } else { label.to_string() }, "set-tool-option", &[("name", name), ("value", value)])
        }))?;
    }
    if tool == "polyline" {
        column.group(|row| [("l", "Line segment", "Liniensegment"), ("a", "Arc segment", "Bogensegment"), ("c", "Close", "Schließen"), ("u", "Undo point", "Punkt zurück")].into_iter().try_for_each(|(word, en, de)| row.button(pick(locale, en, de), "enter-input", &[("text", word)])))?;
    }
    if tool == "insert" {
        let blocks: Vec<(String, String)> = blocks(snapshot).into_iter().map(|(handle, name, _)| (handle.to_string(), name)).collect();
        column.choice(pick(locale, "Block", "Block"), &options.block.to_string(), &blocks, "set-tool-option", &[("name", "block")], locale)?;
    }
    for (name, en, de, value) in fields {
        column.input(pick(locale, en, de), &value, "set-tool-option", &[("name", name)])?;
    }
    Ok(())
}

/// 📚️ Named blocks of a drawing: handle, name and number of entities.
pub fn blocks(snapshot: &DwgSnapshot) -> Vec<(u64, String, usize)> {
    snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref() {
        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) if !block.common.name.starts_with('*') && block.layout_handle.is_none() => Some((object.handle, block.common.name.clone(), block.owned_entity_handles.len())),
        _ => None,
    }).collect()
}

/// 📄️ Layouts in tab order: handle and name; the model layout is left out.
pub fn layouts(snapshot: &DwgSnapshot) -> Vec<(u64, String)> {
    let mut layouts: Vec<_> = snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Layout(layout)) if !layout.name.eq_ignore_ascii_case("model") => Some((layout.tab_order, object.handle, layout.name.clone())),
        _ => None,
    }).collect();
    layouts.sort();
    layouts.into_iter().map(|(_, handle, name)| (handle, name)).collect()
}

/// 📑️ The Model and layout tabs of the canvas, and how many objects the file keeps without showing them.
pub fn sheet_tabs(controller: &'static str, snapshot: &DwgSnapshot, space: u64, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut row = Column::new(controller, "dwg-sheets")?;
    let shown = |active: bool, name: &str| if active { format!("● {name}") } else { name.to_string() };
    row.button(&shown(space == 0, pick(locale, "Model", "Modell")), "switch-space", &[("space", "0")])?;
    let index = index(snapshot);
    for (handle, name) in index.layouts.iter().filter(|(handle, _)| *handle == space).chain(index.layouts.iter().filter(|(handle, _)| *handle != space).take(TAB_LIMIT)) {
        row.button(&shown(space == *handle, name), "switch-space", &[("space", &handle.to_string())])?;
    }
    let tabs = row.row()?;
    let mut warnings = Column::new(controller, "dwg-sheets-warnings")?;
    if !snapshot.not_loaded().is_empty() { warnings.note(&format!("⚠ {}", pick(locale, "Content of this file was not loaded; saving is blocked (see Sheets and Blocks)", "Inhalte dieser Datei wurden nicht geladen; Speichern ist gesperrt (siehe Blätter und Blöcke)")))?; }
    let kept = index.opaque.len();
    if kept > 0 { warnings.note(&format!("⚠ {kept} {}", pick(locale, "objects are kept but not shown (see Sheets and Blocks)", "Objekte bleiben erhalten, werden aber nicht angezeigt (siehe Blätter und Blöcke)")))?; }
    if warnings.nodes.is_empty() { return Ok(tabs); }
    ui::column().try_id("dwg-sheets-frame").map_err(|_| failed("dwg.panel.id"))?.try_children([tabs, warnings.finish()?]).map_err(|_| failed("dwg.panel.child"))?.try_build().map_err(|_| failed("dwg.panel.root"))
}

/// 💬️ Why an object is not shown.
pub fn notice_reason(reason: DwgOpaqueReason, locale: Locale) -> &'static str {
    match reason {
        DwgOpaqueReason::UnknownClass => pick(locale, "unknown kind", "unbekannte Art"),
        DwgOpaqueReason::UnsupportedContent => pick(locale, "content not supported", "Inhalt nicht unterstützt"),
        DwgOpaqueReason::Damaged => pick(locale, "damaged", "beschädigt"),
    }
}

/// 🧾️ Everything a block picture is drawn from: the block record, its members, nested blocks and the layers.
fn preview_sources(snapshot: &DwgSnapshot, index: &DwgIndex, block: u64) -> Vec<DwgLogicalObject> {
    let mut sources: Vec<DwgLogicalObject> = index.layers.iter().filter_map(|&row| snapshot.drawing.objects.get(row as usize).cloned()).collect();
    let mut waiting = vec![block];
    let mut seen = std::collections::HashSet::new();
    while let Some(handle) = waiting.pop() {
        let Some(object) = index.object(snapshot, handle).filter(|_| seen.insert(handle)) else { continue };
        match object.body.as_ref() {
            Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record))) => waiting.extend(record.owned_entity_handles.iter().copied()),
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Insert(insert))) => waiting.push(insert.block_header_handle),
            Some(DwgLogicalObjectBody::Entity(DwgEntityBody::MInsert(array))) => waiting.push(array.insert.block_header_handle),
            _ => {}
        }
        sources.push(object.clone());
    }
    sources
}

/// 🖼️ [`block_preview`], drawn again only when what it shows changed.
fn cached_preview(snapshot: &DwgSnapshot, index: &DwgIndex, block: u64) -> String {
    let sources = preview_sources(snapshot, index, block);
    PREVIEWS.with(|cell| {
        let mut previews = cell.borrow_mut();
        if let Some((_, picture)) = previews.get(&block).filter(|(kept, _)| *kept == sources) { return picture.clone(); }
        let picture = block_preview(snapshot, block);
        if previews.len() >= PREVIEW_LIMIT * 4 { previews.clear(); }
        previews.insert(block, (sources, picture.clone()));
        picture
    })
}

/// 🖼️ The SVG picture of one block as a data address.
pub fn block_preview(snapshot: &DwgSnapshot, block: u64) -> String {
    let svg = DwgScene::build(&snapshot.drawing, &snapshot.header, DwgSpace::Layout(block)).svg(DwgSvgOptions { width: 160, height: 120, dark: false });
    format!("data:image/svg+xml;base64,{}", semio_framework_io_base64::base64_standard_encode(svg))
}

/// 🗃️ Model and layout tabs, blocks library, document information and notices.
pub fn drawing(controller: &'static str, snapshot: &DwgSnapshot, session: &DwgSession, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut column = Column::new(controller, "dwg-drawing")?;
    let index = index(snapshot);
    let missing = snapshot.not_loaded();
    if !missing.is_empty() {
        column.heading(pick(locale, "Missing content", "Fehlende Inhalte"))?;
        column.note(pick(locale, "This content of the file was not loaded. Saving over the file is blocked because it would delete it.", "Diese Inhalte der Datei wurden nicht geladen. Das Überschreiben der Datei ist gesperrt, weil es sie löschen würde."))?;
        for (kind, count) in missing.iter().take(ROW_LIMIT) {
            column.note(&format!("{kind} ×{count}"))?;
        }
        column.button(pick(locale, "Save Copy Without Missing Content", "Kopie ohne fehlende Inhalte speichern"), SAVE_COPY_ACTION, &[])?;
    }
    column.heading(pick(locale, "Sheets", "Blätter"))?;
    let shown = |active: bool, name: &str| if active { format!("● {name}") } else { name.to_string() };
    column.button(&shown(session.space == 0, pick(locale, "Model", "Modell")), "switch-space", &[("space", "0")])?;
    for (handle, name) in index.layouts.iter().cloned().take(LAYOUT_LIMIT) {
        let id = handle.to_string();
        column.group(|row| {
            row.button(&shown(session.space == handle, &name), "switch-space", &[("space", &id)])?;
            row.input(&format!("{} {name}", pick(locale, "Name of", "Name von")), &name, "rename-layout", &[("layout", &id)])?;
            row.icon("arrow-left", &format!("{} {name}", pick(locale, "Move tab left:", "Reiter nach links:")), "move-layout", &[("layout", &id), ("by", "-1")])?;
            row.icon("arrow-right", &format!("{} {name}", pick(locale, "Move tab right:", "Reiter nach rechts:")), "move-layout", &[("layout", &id), ("by", "1")])?;
            row.icon("trash-2", &format!("{} {name}", pick(locale, "Delete layout", "Layout löschen")), "delete-layout", &[("layout", &id)])
        })?;
    }
    if index.layouts.len() > LAYOUT_LIMIT { column.note(&format!("+{}", index.layouts.len() - LAYOUT_LIMIT))?; }
    column.input(pick(locale, "New layout name", "Name des neuen Layouts"), "", "add-layout", &[])?;
    column.heading(pick(locale, "Find", "Suchen"))?;
    column.input(pick(locale, "Find text", "Text suchen"), "", "find-text", &[])?;
    column.group(|row| {
        row.button(pick(locale, "Previous", "Zurück"), "find-previous", &[])?;
        row.button(pick(locale, "Next", "Weiter"), "find-next", &[])
    })?;
    if session.measure == "find" { column.note(&labels::readout(locale, &session.measure, &session.measured))?; }
    for (action, en, de) in [("export-svg", "Export SVG", "SVG exportieren"), ("export-png", "Export PNG", "PNG exportieren"), ("export-pdf", "Export PDF", "PDF exportieren"), ("export-dxf", "Export DXF", "DXF exportieren")] {
        column.button(pick(locale, en, de), action, &[])?;
    }
    column.heading(pick(locale, "Blocks", "Blöcke"))?;
    for (at, (handle, name, count)) in index.blocks.iter().cloned().take(BLOCK_LIMIT).enumerate() {
        let id = handle.to_string();
        if at < PREVIEW_LIMIT {
            let node = column.id();
            let alt = ui::Label(UiText::clipped(&format!("{} {name}", pick(locale, "Preview of block", "Vorschau des Blocks"))));
            column.push(semio_plugin::image_with_source(&node, &cached_preview(snapshot, &index, handle), alt)?)?;
        }
        column.note(&format!("{name} ({count} {})", pick(locale, "objects", "Objekte")))?;
        column.button(&format!("{} {name}", pick(locale, "Insert", "Einfügen:")), "insert-block", &[("block", &id)])?;
        column.input(&format!("{} {name}", pick(locale, "Name of", "Name von")), &name, "rename-block", &[("block", &id)])?;
        column.button(&format!("{} {name}", pick(locale, "Delete block", "Block löschen")), "delete-block", &[("block", &id)])?;
    }
    if index.blocks.len() > BLOCK_LIMIT { column.note(&format!("+{}", index.blocks.len() - BLOCK_LIMIT))?; }
    column.button(pick(locale, "Purge unused", "Unbenutztes entfernen"), "purge-unused", &[])?;
    column.heading(pick(locale, "Document", "Dokument"))?;
    let summary = &snapshot.summary;
    for (en, de, value) in [("Version", "Version", snapshot.version.clone()), ("Title", "Titel", summary.title.clone()), ("Subject", "Thema", summary.subject.clone()), ("Author", "Autor", summary.author.clone()), ("Comments", "Kommentare", summary.comments.clone()), ("Objects", "Objekte", snapshot.drawing.objects.len().to_string()), ("Layers", "Layer", snapshot.drawing.layers.len().to_string())] {
        column.note(&format!("{}: {value}", pick(locale, en, de)))?;
    }
    let notices = &index.opaque;
    if !notices.is_empty() {
        column.heading(pick(locale, "Kept but not shown", "Erhalten, aber nicht darstellbar"))?;
        for (handle, class_name, reason) in notices.iter().take(ROW_LIMIT) {
            column.note(&format!("{class_name} #{handle:X}: {}", notice_reason(*reason, locale)))?;
        }
        if notices.len() > ROW_LIMIT { column.note(&format!("+{}", notices.len() - ROW_LIMIT))?; }
    }
    column.finish()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
