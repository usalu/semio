//! 🖐️ Kit of the EN 1992 signature windows: the member in focus, its diagrams by key, the window definition and the body (a lead of rebar gestures above the diagrams with their table twins and screen-reader text); the gestures are plain data, so each is tested apart from the tree it becomes.

use semio_plugin::{Buildable, HasChildren, tree_item_desc, tree_item_with_action, ui_node_list, BuiltNode, PanelTreeBuilder, TreeWindows, UiAssemblyResult, UiValue, WindowKindDefinition};
use semio_s_artifact_norm_en1992_model::{BarPosition, En1992Snapshot, RcMember};
use semio_s_artifact_norm_en1992_scene::diagrams;
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, diagram_window_definition, norm_action, norm_ui_label, render_diagrams, render_text, ui_value_text, visual_window_id, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::{projection::memo_diagrams, Diagram2d};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🔩️ The bar diameters of the catalogue of EN 10080 in mm, the steps of the diameter gestures.
pub const DIAMETERS_MM: [f64; 11] = [6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0, 25.0, 28.0, 32.0, 40.0];

//#region 🔖️Gestures
/// 🧾️ A value a gesture writes: a number or the record of a new bar layer.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Layer(Vec<(&'static str, Scalar)>),
}

/// 🧾️ A field of a record a gesture writes.
#[derive(Clone, Debug, PartialEq)]
pub enum Scalar {
    Text(String),
    Number(f64),
}

/// ✋️ One rebar gesture of a signature window: the existing event-sourced command it emits (`setField`, `insertItem` or `removeItem`) with its arguments, and its label in both languages.
#[derive(Clone, Debug, PartialEq)]
pub struct Gesture {
    pub id: String,
    pub en: String,
    pub de: String,
    pub action: &'static str,
    pub path: String,
    pub index: Option<usize>,
    pub value: Option<Value>,
}

/// 🎚️ Which layers the gestures of a window address: every layer and the structure (section designer) or the tension layers only (crack width panel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Layout,
    Tension,
}

fn is_tension(position: BarPosition) -> bool {
    matches!(position, BarPosition::Bottom | BarPosition::Tension)
}

fn position_label(position: BarPosition, locale: Locale) -> String {
    match position {
        BarPosition::Bottom => chrome("bottom", "unten", locale),
        BarPosition::Top => chrome("top", "oben", locale),
        BarPosition::Tension => chrome("tension", "Zug", locale),
        BarPosition::Compression => chrome("compression", "Druck", locale),
    }
}

fn step(diameter_mm: f64, up: bool) -> Option<f64> {
    if up { DIAMETERS_MM.iter().copied().find(|d| *d > diameter_mm + 0.5) } else { DIAMETERS_MM.iter().copied().rev().find(|d| *d < diameter_mm - 0.5) }
}

/// ✋️ The gestures of the rebar layout of `member` in the order a user reads them: per layer fewer or more bars and the next smaller or larger catalogue diameter, then, for the layout scope, removing a layer (while two remain) and adding a layer after the last one.
pub fn gestures(member: &RcMember, scope: Scope) -> Vec<Gesture> {
    let layers = format!("members[id={}].longitudinal", member.id);
    let mut out = Vec::new();
    for (index, layer) in member.longitudinal.iter().enumerate().filter(|(_, layer)| scope == Scope::Layout || is_tension(layer.position)) {
        let path = format!("{layers}[id={}]", layer.id);
        let write = |id: &str, en: String, de: String, field: &str, value: f64| Gesture { id: format!("{id}.{}", layer.id), en, de, action: "setField", path: format!("{path}.{field}"), index: None, value: Some(Value::Number(value)) };
        let mm = layer.diameter * 1e3;
        if layer.count > 1 {
            out.push(write("fewer-bars", format!("{}: {} → {} bars", layer.id, layer.count, layer.count - 1), format!("{}: {} → {} Stäbe", layer.id, layer.count, layer.count - 1), "count", f64::from(layer.count - 1)));
        }
        if let Some(more) = layer.count.checked_add(1) {
            out.push(write("more-bars", format!("{}: {} → {more} bars", layer.id, layer.count), format!("{}: {} → {more} Stäbe", layer.id, layer.count), "count", f64::from(more)));
        }
        for (id, up, en, de) in [("smaller-bar", false, "smaller", "kleiner"), ("larger-bar", true, "larger", "größer")] {
            if let Some(next) = step(mm, up) {
                out.push(write(id, format!("{}: Ø{mm:.0} → Ø{next:.0} mm ({en})", layer.id), format!("{}: Ø{mm:.0} → Ø{next:.0} mm ({de})", layer.id), "diameter", next * 1e-3));
            }
        }
        if scope == Scope::Layout && member.longitudinal.len() > 1 {
            out.push(Gesture { id: format!("remove-layer.{}", layer.id), en: format!("Remove layer {}", layer.id), de: format!("Lage {} entfernen", layer.id), action: "removeItem", path: layers.clone(), index: Some(index), value: None });
        }
    }
    if let (Scope::Layout, Some(last)) = (scope, member.longitudinal.last()) {
        let mut number = member.longitudinal.len() + 1;
        while member.longitudinal.iter().any(|layer| layer.id == format!("L{number}")) {
            number += 1;
        }
        let id = format!("L{number}");
        let record = vec![
            ("id", Scalar::Text(id.clone())),
            ("diameter", Scalar::Number(last.diameter)),
            ("count", Scalar::Number(f64::from(last.count))),
            ("position", Scalar::Text(format!("{:?}", last.position))),
            ("anchorageLength", Scalar::Number(last.anchorage_length)),
            ("lapLength", Scalar::Number(last.lap_length)),
            ("bondCondition", Scalar::Text(format!("{:?}", last.bond_condition))),
            ("aggregateSize", Scalar::Number(last.aggregate_size)),
            ("lapShare", Scalar::Number(last.lap_share)),
        ];
        out.push(Gesture { id: format!("add-layer.{id}"), en: format!("Add layer {id} like {}", last.id), de: format!("Lage {id} wie {} hinzufügen", last.id), action: "insertItem", path: layers, index: Some(member.longitudinal.len()), value: Some(Value::Layer(record)) });
    }
    out
}

/// 📝️ The text row of one layer, `L1: Ø16 mm × 4, bottom`.
pub fn layer_summary(member: &RcMember, locale: Locale) -> Vec<(String, String)> {
    member.longitudinal.iter().map(|layer| (layer.id.clone(), format!("{}: Ø{:.0} mm × {}, {}", layer.id, layer.diameter * 1e3, layer.count, position_label(layer.position, locale)))).collect()
}
//#endregion 🔖️Gestures

//#region 🔖️Window
/// 🧱️ The window kind of a signature window: a diagram window under its own id.
pub fn definition(role: &str, en: &str, de: &str, body_key: &str, icon: &str) -> WindowKindDefinition {
    WindowKindDefinition { id: visual_window_id(crate::VARIANT, role), ..diagram_window_definition(crate::VARIANT, LocalizedLabel::native(en, de), body_key, icon) }
}

/// 🎯️ The member a signature window shows: the member the focus names (a derived entity id such as `beam:bar-0` belongs to `beam`), else the first member.
pub fn member_of<'a>(document: &'a En1992Snapshot, focus: Option<&str>) -> Option<&'a RcMember> {
    let base = focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base));
    base.and_then(|id| document.members.iter().find(|member| member.id == id)).or_else(|| document.members.first())
}

/// 📈️ The diagrams of `member` whose key (the part before `:` of the diagram id) is one of `keys`, in key order.
pub fn member_diagrams(document: &En1992Snapshot, report: &CheckReport, member: &str, keys: &[&str]) -> Vec<Diagram2d> {
    let all = memo_diagrams(crate::VARIANT, document, report, member, || diagrams(document, report, Some(member)));
    keys.iter().flat_map(|key| all.iter().filter(move |diagram| diagram.id.split(':').next() == Some(*key))).cloned().collect()
}

fn gesture_args(gesture: &Gesture) -> UiAssemblyResult<UiValue> {
    let mut entries = vec![("path", ui_value_text(&gesture.path)?)];
    if let Some(index) = gesture.index {
        entries.push(("index", UiValue::Number(index as f64)));
    }
    match &gesture.value {
        None => {}
        Some(Value::Number(value)) => entries.push(("value", UiValue::Number(*value))),
        Some(Value::Layer(fields)) => {
            let record = fields.iter().map(|(key, scalar)| Ok((*key, match scalar { Scalar::Text(text) => ui_value_text(text)?, Scalar::Number(number) => UiValue::Number(*number) }))).collect::<UiAssemblyResult<Vec<_>>>()?;
            entries.push(("value", action_args_map(record)?));
        }
    }
    action_args_map(entries)
}

fn lead(body_key: &str, member: &RcMember, scope: Scope, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let summary = layer_summary(member, locale);
    let rows = summary.iter().map(|(id, text)| tree_item_desc(format!("{body_key}.layer.{id}"), norm_ui_label(text.clone())?, None)).chain(gestures(member, scope).into_iter().map(|gesture| {
        let label = chrome(&gesture.en, &gesture.de, locale);
        tree_item_with_action(format!("{body_key}.gesture.{}", gesture.id), norm_ui_label(label)?, None, norm_action(controller_id, gesture.action, Some(gesture_args(&gesture)?))?)
    }));
    let title = if scope == Scope::Layout { chrome("Rebar layout", "Bewehrungslagen", locale) } else { chrome("Tension reinforcement", "Zugbewehrung", locale) };
    PanelTreeBuilder::new(format!("{body_key}.lead").as_str())?.section(&format!("{body_key}.lead.layers"), Some(norm_ui_label(title)?), true, ui_node_list(rows)?)?.build()
}

/// 🪟️ The body of a signature window: the optional rebar lead, then the diagrams of the member in focus with their table twins; an empty document shows a hint. `controller_id` is `None` in a read-only context, which drops the lead and keeps every marker row read-only.
pub fn render(body_key: &str, keys: &[&str], scope: Option<Scope>, document: &En1992Snapshot, report: &CheckReport, focus: Option<&str>, windows: &TreeWindows<'_>, locale: Locale, controller_id: Option<&'static str>) -> UiAssemblyResult<BuiltNode> {
    let Some(member) = member_of(document, focus) else { return render_text(chrome("The document has no reinforced concrete member.", "Das Dokument enthält kein Stahlbetonbauteil.", locale)) };
    let shown = member_diagrams(document, report, &member.id, keys);
    let body = render_diagrams(body_key, &shown, &DiagramsWindowSpec { controller_id, ..DiagramsWindowSpec::default() }, windows, locale)?;
    let (Some(scope), Some(controller_id)) = (scope, controller_id) else { return Ok(body) };
    semio_plugin::plugin_app_close_prelude::column().try_children(vec![lead(body_key, member, scope, locale, controller_id)?, body]).map_err(|_| semio_s_plugin_norm_app_surface::ui_error("ui.node.children")).and_then(|column| column.try_build().map_err(|_| semio_s_plugin_norm_app_surface::ui_error("ui.node.children")))
}
//#endregion 🔖️Window

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod tests;
