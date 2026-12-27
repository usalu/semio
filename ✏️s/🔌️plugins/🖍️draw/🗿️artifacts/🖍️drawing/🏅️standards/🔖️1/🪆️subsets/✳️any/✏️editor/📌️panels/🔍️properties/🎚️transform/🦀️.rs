//! 🎚️ The inspector's transform panel: typed geometry about a reference point, alignment against the artboard or the key
//! layer, exact spacing, group depth and the panel settings. Every row dispatches `editSelection`.
use super::{error, selection_actions::SelectionActionEligibility, text, ROOT};
use crate::terminology::DrawingPlayLabels;
use crate::{drawing_play_action, ui_value_map, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PanelTreeBuilder, TreeWindows, UiAssemblyResult};
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_s_artifact_draw_drawing_geometry::transform_panel::{reference_point, option_ids, panel_options, unit_factor, PanelOptions, LARGE_STEPS, SMALL_STEPS, UNITS};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_model::{layer_base, selected_drawing_layers, DrawingLayerNode};
use semio_ui_contract as ui;
use semio_ui_locale::LabelText;
use std::collections::BTreeMap;

pub const SECTION: &str = "drawing-inspector.transform";
pub const ALIGN: &str = "drawing-inspector.align";
pub const PREFERENCES: &str = "drawing-inspector.preferences";

/// 🏷️ The prefix of the panel setting that holds the last transform.
pub const AGAIN: &str = "again:";

/// 📦️ The selected layers without an ancestor in the selection, each with its parent's world matrix and world bounds.
pub fn selected_roots<'a>(document:&'a DrawingSnapshot,selected:&[&DrawingLayerNode],texts:&std::collections::BTreeMap<String,[f64;4]>)->Result<Vec<(&'a DrawingLayerNode,[f64;6],[f64;4])>,Fault> {
    let wanted=selected.iter().map(|layer|&layer_base(layer).id).collect::<std::collections::BTreeSet<_>>();
    let mut stack=vec![(&document.layers,0usize,[1.0,0.0,0.0,1.0,0.0,0.0],true,false)];
    let mut items=Vec::new();
    let mut remaining=4_096usize;
    while let Some((layers,index,parent,editable,ancestor_selected))=stack.last_mut() {
        let Some(layer)=layers.get(*index) else {stack.pop();continue;};
        *index+=1;
        remaining=remaining.checked_sub(1).ok_or_else(||Fault::from("drawing.artboard.exceeds-arrangement-capacity"))?;
        let base=layer_base(layer);
        let chosen=wanted.contains(&base.id);
        let editable=*editable && base.visible && !base.locked;
        let ancestor_selected=*ancestor_selected;
        let parent=*parent;
        if chosen {
            if !editable {return Err(Fault::from("drawing.layer.unlock-and-show-selected-layers-and-their-groups"));}
            if !ancestor_selected {
                let (x,y,width,height)=semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_measured(layer,parent,texts).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "The layer has no editable bounds"))?;
                items.push((layer,parent,[x,y,width,height]));
            }
        }
        let matrix=semio_s_artifact_draw_drawing_geometry::multiply(parent,semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&base.transform));
        if let DrawingLayerNode::Group(group)=layer {stack.push((&group.children,0,matrix,editable,ancestor_selected || chosen));}
    }
    Ok(items)
}

/// 🔢️ What the six panel fields read for a selection, lengths in drawing units and angles in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Readings {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation: f64,
    pub skew: f64,
}

impl Readings {
    pub fn get(&self, field: &str) -> f64 {
        match field { "x" => self.x, "y" => self.y, "width" => self.width, "height" => self.height, "rotation" => self.rotation, _ => self.skew }
    }
}

/// 🧺️ Selected layers with their parent matrix and world bounds.
pub type Items<'a> = Vec<(&'a DrawingLayerNode, [f64; 6], [f64; 4])>;

/// 📦️ [`selected_roots`] of the layers `ids`, refusing an empty result.
pub fn roots<'a>(document: &'a DrawingSnapshot, ids: &[String], texts: &BTreeMap<String, [f64; 4]>) -> Result<Items<'a>, Fault> {
    let selected = selected_drawing_layers(document, ids);
    let items = selected_roots(document, &selected, texts)?;
    if items.is_empty() { return Err(Fault::from("drawing.selection.layer-required")); }
    Ok(items)
}

/// 🔲️ The bounds around all `items`.
pub fn union(items: &Items<'_>) -> [f64; 4] {
    let [left, top, right, bottom] = items.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[left, top, right, bottom], (_, _, [x, y, width, height])| [left.min(*x), top.min(*y), right.max(x + width), bottom.max(y + height)]);
    [left, top, right - left, bottom - top]
}

/// 📖️ The readings of `items` about the reference point `reference`.
pub fn read(items: &Items<'_>, reference: u8) -> Readings {
    let bounds = union(items);
    let [x, y] = reference_point(bounds, reference);
    let (rotation, skew) = match items.as_slice() {
        [(layer, parent, _)] => {
            let local = &layer_base(layer).transform;
            let world = multiply(*parent, drawing_transform_to_matrix(local));
            (world[1].atan2(world[0]).to_degrees(), if local.scale_y == 0.0 { 0.0 } else { (local.shear / local.scale_y).atan().to_degrees() })
        }
        _ => (0.0, 0.0),
    };
    Readings { x, y, width: bounds[2], height: bounds[3], rotation, skew }
}

/// 📖️ The panel readings of the selected layers, `None` without any editable one.
pub fn readings(document: &DrawingSnapshot, ids: &[String], texts: &BTreeMap<String, [f64; 4]>, reference: u8) -> Option<Readings> {
    roots(document, ids, texts).ok().map(|items| read(&items, reference))
}

/// 🔁️ The last transform held in the panel settings.
pub fn last_transform(settings: &[String]) -> Option<[f64; 6]> {
    let numbers = settings.iter().find_map(|id| id.strip_prefix(AGAIN))?.split(',').map(|number| number.parse::<f64>().ok().filter(|number| number.is_finite())).collect::<Option<Vec<_>>>()?;
    numbers.try_into().ok()
}

/// 🚪️ The group around the first selected layer.
pub fn enclosing(document: &DrawingSnapshot, ids: &[String]) -> Option<String> {
    semio_s_artifact_draw_drawing_model::find_drawing_layer_location(document, ids.first()?).and_then(|location| location.parent_id).map(|id| id.to_string_owner())
}

/// 🧾️ The rows of the panel by the section that shows them.
#[derive(Default)]
pub(super) struct Panel {
    geometry: Vec<Row>,
    align: Vec<Row>,
    preferences: Vec<Row>,
}

/// 🧾️ One row of the panel.
#[derive(Clone)]
enum Row {
    Number { operation: &'static str, label: LabelText, value: String, disabled: bool },
    Choice { id: &'static str, label: LabelText, value: String, items: Vec<(String, String)> },
    Action { operation: String, label: String },
}

fn shown(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 { "0".to_string() } else { rounded.to_string() }
}

fn choices(options: &PanelOptions, labels: &DrawingPlayLabels) -> [Row; 5] {
    let [reference, lock, unit, small, large] = option_ids(options);
    let places = [labels.reference_top_left, labels.reference_top, labels.reference_top_right, labels.reference_left, labels.reference_centre, labels.reference_right, labels.reference_bottom_left, labels.reference_bottom, labels.reference_bottom_right];
    let steps = |name: &str, steps: &[f64]| steps.iter().map(|step| (format!("{name}:{step}"), step.to_string())).collect::<Vec<_>>();
    [
        Row::Choice { id: "reference", label: labels.reference_point, value: reference, items: places.iter().enumerate().map(|(index, label)| (format!("reference:{index}"), label.as_str().to_string())).collect() },
        Row::Choice { id: "lock", label: labels.proportion_lock, value: lock, items: vec![("lock:false".into(), labels.toggle_off.as_str().into()), ("lock:true".into(), labels.toggle_on.as_str().into())] },
        Row::Choice { id: "unit", label: labels.unit, value: unit, items: UNITS.iter().map(|(unit, _)| (format!("unit:{unit}"), unit.to_string())).collect() },
        Row::Choice { id: "small", label: labels.small_step, value: small, items: steps("small", &SMALL_STEPS) },
        Row::Choice { id: "large", label: labels.large_step, value: large, items: steps("large", &LARGE_STEPS) },
    ]
}

fn find(labels: &DrawingPlayLabels) -> Row { Row::Number { operation: "find", label: labels.find_layers, value: String::new(), disabled: false } }

/// 🔎️ The row that selects layers by name.
pub(super) fn find_row(labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> { row(&find(labels)) }

fn rows(document: &DrawingSnapshot, ids: &[String], selected: &[&DrawingLayerNode], eligibility: &SelectionActionEligibility, settings: &[String], texts: &BTreeMap<String, [f64; 4]>, labels: &DrawingPlayLabels) -> Panel {
    let options = panel_options(settings.iter().map(String::as_str));
    let mut panel = Panel::default();
    let Some(read) = readings(document, ids, texts, options.reference) else { return panel };
    let locked = eligibility.locked;
    let factor = unit_factor(options.unit).unwrap_or(1.0);
    let single = selected.len() == 1;
    for (operation, label, value, disabled) in [
        ("setX", labels.position_x, read.x / factor, locked),
        ("setY", labels.position_y, read.y / factor, locked),
        ("setWidth", labels.width, read.width / factor, locked),
        ("setHeight", labels.height, read.height / factor, locked),
        ("setRotation", labels.rotation, read.rotation, locked),
        ("setSkew", labels.shear, read.skew, locked || !single),
    ] {
        panel.geometry.push(Row::Number { operation, label, value: shown(value), disabled });
    }
    panel.preferences.extend(choices(&options, labels));
    panel.preferences.push(find(labels));
    if locked { return panel; }
    let rows = &mut panel.align;
    let aligned = [
        ("alignLeft", labels.align_left), ("alignCenter", labels.align_center), ("alignRight", labels.align_right),
        ("alignTop", labels.align_top), ("alignMiddle", labels.align_middle), ("alignBottom", labels.align_bottom),
        ("distributeHorizontal", labels.distribute_horizontal), ("distributeVertical", labels.distribute_vertical),
    ];
    let count = eligibility.arrangement_count;
    for (base, label) in aligned {
        if base.starts_with("align") || count >= 3 { rows.push(Row::Action { operation: format!("{base}ToArtboard"), label: format!("{} · {}", label.as_str(), labels.to_artboard.as_str()) }); }
    }
    if count >= 2 {
        for (base, label) in aligned.iter().take(6) { rows.push(Row::Action { operation: format!("{base}ToKey"), label: format!("{} · {}", label.as_str(), labels.to_key.as_str()) }); }
        rows.push(Row::Number { operation: "spaceHorizontal", label: labels.space_horizontal, value: String::new(), disabled: false });
        rows.push(Row::Number { operation: "spaceVertical", label: labels.space_vertical, value: String::new(), disabled: false });
    }
    if matches!(selected, [DrawingLayerNode::Group(_)]) { rows.push(Row::Action { operation: "enterGroup".into(), label: labels.enter_group.as_str().into() }); }
    if enclosing(document, ids).is_some() { rows.push(Row::Action { operation: "leaveGroup".into(), label: labels.leave_group.as_str().into() }); }
    if last_transform(settings).is_some() { rows.push(Row::Action { operation: "duplicateAgain".into(), label: labels.duplicate_again.as_str().into() }); }
    panel
}

fn edit(operation: &str) -> UiAssemblyResult<semio_plugin::UiValue> { ui_value_map([("operation", ui_value_text(operation)?)]) }

fn row(row: &Row) -> UiAssemblyResult<BuiltNode> {
    let (id, label, control) = match row {
        Row::Action { operation, label } => {
            return semio_plugin::tree_item_with_action(format!("{ROOT}.{operation}"), ui::Label(text(label)?), None, drawing_play_action("editSelection", Some(edit(operation)?))?);
        }
        Row::Number { operation, label, value, disabled } => {
            let (action, args) = drawing_play_action("editSelection", Some(edit(operation)?))?;
            let control = ui::input(InputKind::Text).value(text(value)?).disabled(*disabled).commit(text("blur")?)
                .try_id(format!("{ROOT}.{operation}.input")).map_err(|_| error())?.try_label(label.as_str()).map_err(|_| error())?
                .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?;
            (*operation, label, control)
        }
        Row::Choice { id, label, value, items } => {
            let (action, args) = drawing_play_action("editSelection", Some(edit("option")?))?;
            let mut select = ui::select(text(value)?).try_id(format!("{ROOT}.{id}.input")).map_err(|_| error())?.try_label(label.as_str()).map_err(|_| error())?;
            for (value, name) in items { select = select.try_item(text(value)?, ui::Label(text(name)?)).map_err(|_| error())?; }
            (*id, label, select.try_on_with(Trigger::Change, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())?)
        }
    };
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("{ROOT}.{id}")).map_err(|_| error())?.try_child(control).map_err(|_| error())?.try_build().map_err(|_| error())
}

/// 🎛️ The transform panel of the selected layers, empty while one of them is hidden.
pub(super) fn panel(document: &DrawingSnapshot, ids: &[String], selected: &[&DrawingLayerNode], eligibility: &SelectionActionEligibility, settings: &[String], texts: &BTreeMap<String, [f64; 4]>, labels: &DrawingPlayLabels) -> Panel {
    if selected.iter().any(|layer| !layer_base(layer).visible) { return Panel::default(); }
    rows(document, ids, selected, eligibility, settings, texts, labels)
}

fn append(tree: PanelTreeBuilder, windows: &TreeWindows<'_>, id: &str, label: LabelText, open: bool, rows: &[Row]) -> UiAssemblyResult<PanelTreeBuilder> {
    if rows.is_empty() { return Ok(tree); }
    tree.window_section(windows, id, Some(ui::Label(text(label.as_str())?)), open, rows, row)
}

impl Panel {
    /// 📐️ Position, size, rotation and shear.
    pub(super) fn geometry(&self, tree: PanelTreeBuilder, windows: &TreeWindows<'_>, labels: &DrawingPlayLabels) -> UiAssemblyResult<PanelTreeBuilder> {
        append(tree, windows, SECTION, labels.transform, true, &self.geometry)
    }

    /// 🧲️ Alignment, spacing and group depth.
    pub(super) fn align(&self, tree: PanelTreeBuilder, windows: &TreeWindows<'_>, labels: &DrawingPlayLabels) -> UiAssemblyResult<PanelTreeBuilder> {
        append(tree, windows, ALIGN, labels.align_section, true, &self.align)
    }

    /// ⚙️ Reference point, unit and nudge steps, closed until asked for.
    pub(super) fn preferences(&self, tree: PanelTreeBuilder, windows: &TreeWindows<'_>, labels: &DrawingPlayLabels) -> UiAssemblyResult<PanelTreeBuilder> {
        append(tree, windows, PREFERENCES, labels.preferences_section, false, &self.preferences)
    }
}
