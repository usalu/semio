//! 🖐️ Kit of the EN 1994 signature windows: the beam or slab in focus, the gestures of each window (steel section picker, slab thickness, sheeting height, stud insertion and removal), the window definition and the body (a lead of gestures above the diagrams with their table twins and screen-reader text); the gestures are plain data, so each is tested apart from the tree it becomes.

use semio_plugin::{tree_item_with_action, ui_node_list, Buildable, BuiltNode, HasChildren, PanelTreeBuilder, TreeWindows, UiAssemblyResult, UiValue, WindowKindDefinition};
use semio_s_artifact_norm_en1994_model::{CompositeBeam, CompositeSlab, En1994Snapshot, Stud, SteelSection};
use semio_s_artifact_norm_en1994_scene::{diagrams, names};
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, diagram_window_definition, norm_action, norm_ui_label, render_diagrams, render_text, ui_error, ui_value_text, visual_window_id, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::{projection::memo_diagrams, Diagram2d};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🏗️ The rolled sections of the catalogue the picker offers.
pub const SECTIONS: [&str; 11] = ["HEB300", "HEB320", "HEB340", "HEB360", "HEB400", "HEB450", "HEB500", "HEB550", "HEB600", "HEB650", "HEB700"];

/// 〰️ The sheeting heights in m of the usual profiles, the steps of the sheeting gestures.
pub const SHEETING_HEIGHTS: [f64; 5] = [0.045, 0.050, 0.060, 0.080, 0.100];

/// 🧱️ The step of the thickness gestures in m.
pub const THICKNESS_STEP: f64 = 0.01;

//#region 🔖️Gestures
/// 🧾️ A value a gesture writes: a number, a text or the record of a new stud.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
    Record(Vec<(&'static str, Scalar)>),
}

/// 🧾️ A field of a record a gesture writes.
#[derive(Clone, Debug, PartialEq)]
pub enum Scalar {
    Text(String),
    Number(f64),
}

/// ✋️ One gesture of a signature window: the existing event-sourced command it emits (`setField`, `insertItem` or `removeItem`) with its arguments, its label in both languages, and for a choice whether it is the current one.
#[derive(Clone, Debug, PartialEq)]
pub struct Gesture {
    pub id: String,
    pub en: String,
    pub de: String,
    pub action: &'static str,
    pub path: String,
    pub index: Option<usize>,
    pub value: Option<Value>,
    pub selected: Option<bool>,
}

fn set(id: String, en: String, de: String, path: String, value: Value, selected: Option<bool>) -> Gesture {
    Gesture { id, en, de, action: "setField", path, index: None, value: Some(value), selected }
}

fn step(value: f64, up: bool, steps: &[f64]) -> Option<f64> {
    if up { steps.iter().copied().find(|s| *s > value + 5.0e-4) } else { steps.iter().copied().rev().find(|s| *s < value - 5.0e-4) }
}

fn thickness_and_sheeting(prefix: &str, thickness_field: &str, thickness: f64, sheeting_field: &str, sheeting: f64) -> Vec<Gesture> {
    let mut out = Vec::new();
    for (id, delta, en, de) in [("thinner", -THICKNESS_STEP, "thinner", "dünner"), ("thicker", THICKNESS_STEP, "thicker", "dicker")] {
        let next = thickness + delta;
        out.push(set(format!("{id}-slab"), format!("Slab {:.0} → {:.0} mm ({en})", thickness * 1e3, next * 1e3), format!("Platte {:.0} → {:.0} mm ({de})", thickness * 1e3, next * 1e3), format!("{prefix}.{thickness_field}"), Value::Number(next), None));
    }
    for (id, up, en, de) in [("lower-sheeting", false, "lower", "niedriger"), ("higher-sheeting", true, "higher", "höher")] {
        if let Some(next) = step(sheeting, up, &SHEETING_HEIGHTS) {
            out.push(set(id.into(), format!("Sheeting {:.0} → {:.0} mm ({en})", sheeting * 1e3, next * 1e3), format!("Profilblech {:.0} → {:.0} mm ({de})", sheeting * 1e3, next * 1e3), format!("{prefix}.{sheeting_field}"), Value::Number(next), None));
        }
    }
    out
}

/// ✋️ The gestures of the composite section of `beam`: the steel section picker writing `steel.designation` (the current section marked selected), thinner or thicker slab writing `slabThicknessM`, and the next lower or higher catalogue sheeting writing `sheeting.heightM`.
pub fn composite_gestures(beam: &CompositeBeam) -> Vec<Gesture> {
    let prefix = format!("beams[id={}]", beam.id);
    let current = SteelSection::normalize_designation(&beam.steel.designation);
    let mut out: Vec<Gesture> = SECTIONS.iter().filter(|name| SteelSection::from_catalogue(name).is_some()).map(|name| set(format!("steel.{name}"), (*name).to_owned(), (*name).to_owned(), format!("{prefix}.steel.designation"), Value::Text((*name).to_owned()), Some(*name == current))).collect();
    out.extend(thickness_and_sheeting(&prefix, "slabThicknessM", beam.slab_thickness_m, "sheeting.heightM", beam.sheeting.height_m));
    out
}

/// 📍️ Where the next stud of a span goes: one mean pitch after the last stud, or into the middle of the widest gap when that lies beyond the span and every stud.
fn next_stud_position(span: f64, mut positions: Vec<f64>) -> f64 {
    positions.sort_by(f64::total_cmp);
    let Some(last) = positions.last().copied() else { return 0.0 };
    let next = last + span / positions.len().max(2) as f64;
    if next <= span.max(last) {
        return next;
    }
    let starts = std::iter::once(0.0).chain(positions.iter().copied());
    starts.zip(&positions).max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0))).map_or(last, |(from, to)| (from + to) / 2.0)
}

/// ✋️ The gestures of the stud layout of `beam`: adding a copy of the last stud at the next free position (or a standard Ø19 mm stud at the start of a beam without studs) with `insertItem`, and removing the last stud with `removeItem`.
pub fn stud_gestures(document: &En1994Snapshot, beam: &CompositeBeam) -> Vec<Gesture> {
    let own: Vec<(usize, &Stud)> = document.studs.iter().enumerate().filter(|(_, stud)| stud.beam_id == beam.id).collect();
    let last = own.iter().max_by(|a, b| a.1.x_m.total_cmp(&b.1.x_m)).copied();
    let mut number = own.len() + 1;
    while document.studs.iter().any(|stud| stud.id == format!("{}-stud-{number}", beam.id)) {
        number += 1;
    }
    let id = format!("{}-stud-{number}", beam.id);
    let x = next_stud_position(beam.span_m, own.iter().map(|(_, stud)| stud.x_m).collect());
    let (diameter, height, strength) = last.map_or((0.019, 0.100, 450.0e6), |(_, stud)| (stud.diameter_m, stud.height_m, stud.f_u_pa));
    let record = vec![("id", Scalar::Text(id.clone())), ("beamId", Scalar::Text(beam.id.clone())), ("xM", Scalar::Number(x)), ("diameterM", Scalar::Number(diameter)), ("heightM", Scalar::Number(height)), ("fUPa", Scalar::Number(strength))];
    let mut out = vec![Gesture { id: format!("add-stud.{id}"), en: format!("Add stud {} at x = {x:.2} m", names::stud(&id)), de: format!("Dübel {} bei x = {} m hinzufügen", names::stud(&id), semio_s_plugin_norm_compliance::german_number(format_args!("{x:.2}"))), action: "insertItem", path: "studs".into(), index: Some(document.studs.len()), value: Some(Value::Record(record)), selected: None }];
    if let Some((index, stud)) = last {
        out.push(Gesture { id: format!("remove-stud.{}", stud.id), en: format!("Remove stud {} at x = {:.2} m", names::stud(&stud.id), stud.x_m), de: format!("Dübel {} bei x = {} m entfernen", names::stud(&stud.id), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", stud.x_m))), action: "removeItem", path: "studs".into(), index: Some(index), value: None, selected: None });
    }
    out
}

/// ✋️ The gestures of the composite slab `slab`: thinner or thicker concrete writing `concreteThicknessM` and the next lower or higher catalogue sheeting writing `sheeting.heightM`.
pub fn slab_gestures(slab: &CompositeSlab) -> Vec<Gesture> {
    thickness_and_sheeting(&format!("slabs[id={}]", slab.id), "concreteThicknessM", slab.concrete_thickness_m, "sheeting.heightM", slab.sheeting.height_m)
}
//#endregion 🔖️Gestures

//#region 🔖️Focus
fn base(focus: Option<&str>) -> Option<&str> {
    focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base))
}

/// 🎯️ The beam a signature window shows: the beam the focus names (a derived entity id such as `beam-B1:stud-3` belongs to `beam-B1`), else the first beam.
pub fn beam_of<'a>(document: &'a En1994Snapshot, focus: Option<&str>) -> Option<&'a CompositeBeam> {
    base(focus).and_then(|id| document.beams.iter().find(|beam| beam.id == id)).or_else(|| document.beams.first())
}

/// 🎯️ The slab a signature window shows: the slab the focus names, else the first slab.
pub fn slab_of<'a>(document: &'a En1994Snapshot, focus: Option<&str>) -> Option<&'a CompositeSlab> {
    base(focus).and_then(|id| document.slabs.iter().find(|slab| slab.id == id)).or_else(|| document.slabs.first())
}

/// 📈️ The diagrams of `entity` whose key (the part before `:` of the diagram id) is one of `keys`, in key order.
pub fn entity_diagrams(document: &En1994Snapshot, report: &CheckReport, entity: &str, keys: &[&str]) -> Vec<Diagram2d> {
    let all = memo_diagrams(crate::VARIANT, document, report, entity, || diagrams(document, report, Some(entity)));
    keys.iter().flat_map(|key| all.iter().filter(move |diagram| diagram.id.split_once(':').is_some_and(|(head, tail)| head == *key && tail == entity))).cloned().collect()
}
//#endregion 🔖️Focus

//#region 🔖️Window
/// 🧱️ The window kind of a signature window: a diagram window under its own id.
pub fn definition(role: &str, en: &str, de: &str, body_key: &str, icon: &str) -> WindowKindDefinition {
    WindowKindDefinition { id: visual_window_id(crate::VARIANT, role), ..diagram_window_definition(crate::VARIANT, LocalizedLabel::native(en, de), body_key, icon) }
}

fn gesture_args(gesture: &Gesture) -> UiAssemblyResult<UiValue> {
    let mut entries = vec![("path", ui_value_text(&gesture.path)?)];
    if let Some(index) = gesture.index {
        entries.push(("index", UiValue::Number(index as f64)));
    }
    match &gesture.value {
        None => {}
        Some(Value::Number(value)) => entries.push(("value", UiValue::Number(*value))),
        Some(Value::Text(text)) => entries.push(("value", ui_value_text(text)?)),
        Some(Value::Record(fields)) => {
            let record = fields.iter().map(|(key, scalar)| Ok((*key, match scalar { Scalar::Text(text) => ui_value_text(text)?, Scalar::Number(number) => UiValue::Number(*number) }))).collect::<UiAssemblyResult<Vec<_>>>()?;
            entries.push(("value", action_args_map(record)?));
        }
    }
    action_args_map(entries)
}

fn row_label(gesture: &Gesture, locale: Locale) -> String {
    let text = chrome(&gesture.en, &gesture.de, locale);
    match gesture.selected {
        Some(true) => format!("● {text} · {}", chrome("selected", "gewählt", locale)),
        Some(false) => format!("○ {text}"),
        None => text,
    }
}

fn lead(body_key: &str, title: (&str, &str), gestures: &[Gesture], locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let rows = gestures.iter().map(|gesture| tree_item_with_action(format!("{body_key}.gesture.{}", gesture.id), norm_ui_label(row_label(gesture, locale))?, None, norm_action(controller_id, gesture.action, Some(gesture_args(gesture)?))?));
    PanelTreeBuilder::new(format!("{body_key}.lead").as_str())?.section(&format!("{body_key}.lead.gestures"), Some(norm_ui_label(chrome(title.0, title.1, locale))?), true, ui_node_list(rows)?)?.build()
}

/// 🪟️ The body of a signature window: the lead of gestures (editor only) above the diagrams with their table twins and screen-reader text.
pub fn body(body_key: &str, title: (&str, &str), gestures: &[Gesture], diagrams: &[Diagram2d], windows: &TreeWindows<'_>, locale: Locale, controller_id: Option<&'static str>) -> UiAssemblyResult<BuiltNode> {
    let shown = render_diagrams(body_key, diagrams, &DiagramsWindowSpec { controller_id, ..DiagramsWindowSpec::default() }, windows, locale)?;
    let Some(controller_id) = controller_id else { return Ok(shown) };
    semio_plugin::plugin_app_close_prelude::column().try_children(vec![lead(body_key, title, gestures, locale, controller_id)?, shown]).map_err(|_| ui_error("ui.node.children")).and_then(|column| column.try_build().map_err(|_| ui_error("ui.node.children")))
}

/// 📝️ The hint of a window whose subject the document lacks.
pub fn missing(en: &str, de: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_text(chrome(en, de, locale))
}
//#endregion 🔖️Window

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod tests;
