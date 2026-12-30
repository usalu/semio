//! 🖐️ Kit of the EN 1993 signature windows: the member and joint in focus, the gestures of each window (catalogue picker, buckling length factors, bolt pattern), the window definition and the body (a lead of gestures above the diagrams with their table twins and screen-reader text); the gestures are plain data, so each is tested apart from the tree it becomes.

use semio_plugin::{tree_item_desc, tree_item_with_action, ui_node_list, Buildable, BuiltNode, HasChildren, PanelTreeBuilder, TreeWindows, UiAssemblyResult, UiValue, WindowKindDefinition};
use semio_s_artifact_norm_en1993_model::{En1993Snapshot, SteelJoint, SteelMember};
use semio_s_artifact_norm_en1993_scene::diagrams;
use semio_s_plugin_norm_app_surface::{action_args_map, chrome, diagram_window_definition, norm_action, norm_ui_label, render_diagrams, render_text, ui_error, ui_value_text, visual_window_id, DiagramsWindowSpec};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_plugin_norm_structural_scene::{projection::memo_diagrams, Diagram2d};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🔩️ The bolt diameters of the usual catalogue in m, the steps of the diameter gestures.
pub const BOLT_DIAMETERS: [f64; 7] = [0.012, 0.016, 0.020, 0.022, 0.024, 0.027, 0.030];

/// 📏️ The effective length factors of the Euler cases (EN 1993-1-1 Table 6.2 and annex notes) offered as buckling length gestures.
pub const LENGTH_FACTORS: [f64; 4] = [0.5, 0.7, 1.0, 2.0];

//#region 🔖️Gestures
/// 🧾️ A value a gesture writes.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
}

/// ✋️ One gesture of a signature window: the existing event-sourced command `setField` with its path and value, its label in both languages, and for a choice whether it is the current one.
#[derive(Clone, Debug, PartialEq)]
pub struct Gesture {
    pub id: String,
    pub en: String,
    pub de: String,
    pub path: String,
    pub value: Value,
    pub selected: Option<bool>,
}

fn write(id: String, en: String, de: String, path: String, value: Value, selected: Option<bool>) -> Gesture {
    Gesture { id, en, de, path, value, selected }
}

/// ✋️ The catalogue picker of a member: one gesture per section of the catalogue writing `sectionId`, the current one marked selected.
pub fn profile_gestures(document: &En1993Snapshot, member: &SteelMember) -> Vec<Gesture> {
    document.sections.iter().map(|section| write(format!("section.{}", section.id), section.designation.clone(), section.designation.clone(), format!("members[id={}].sectionId", member.id), Value::Text(section.id.clone()), Some(section.id == member.section_id))).collect()
}

/// ✋️ The buckling length gestures of a member: for each axis the length factors 0.5, 0.7, 1.0 and 2.0 of the member length writing `bucklingLengthY` or `bucklingLengthZ`, the current length marked selected.
pub fn buckling_gestures(member: &SteelMember) -> Vec<Gesture> {
    let axes = [("y", "y–y", "bucklingLengthY", member.buckling_length_y), ("z", "z–z", "bucklingLengthZ", member.buckling_length_z)];
    axes.into_iter()
        .flat_map(|(key, label, field, current)| {
            LENGTH_FACTORS.into_iter().map(move |factor| {
                let length = factor * member.length;
                let text = format!("{label}: k = {factor:.1} → {length:.2} m");
                write(format!("length-{key}.{factor:.1}"), text.clone(), semio_s_plugin_norm_compliance::german_number(&text), format!("members[id={}].{field}", member.id), Value::Number(length), Some((current - length).abs() < 1.0e-6))
            })
        })
        .collect()
}

fn step(diameter: f64, up: bool) -> Option<f64> {
    if up { BOLT_DIAMETERS.iter().copied().find(|d| *d > diameter + 5.0e-4) } else { BOLT_DIAMETERS.iter().copied().rev().find(|d| *d < diameter - 5.0e-4) }
}

/// ✋️ The bolt pattern gestures of a joint: fewer or more rows and bolts per row (never below one) writing `boltRows` and `boltsPerRow`, and the next smaller or larger catalogue diameter writing `boltDiameter`.
pub fn connection_gestures(joint: &SteelJoint) -> Vec<Gesture> {
    let path = |field: &str| format!("joints[id={}].{field}", joint.id);
    let mut out = Vec::new();
    for (key, en, de, field, count) in [("rows", "rows", "Reihen", "boltRows", joint.bolt_rows), ("per-row", "bolts per row", "Schrauben je Reihe", "boltsPerRow", joint.bolts_per_row)] {
        if count > 1 {
            out.push(write(format!("fewer-{key}"), format!("{count} → {} {en}", count - 1), format!("{count} → {} {de}", count - 1), path(field), Value::Number(f64::from(count - 1)), None));
        }
        if let Some(more) = count.checked_add(1) {
            out.push(write(format!("more-{key}"), format!("{count} → {more} {en}"), format!("{count} → {more} {de}"), path(field), Value::Number(f64::from(more)), None));
        }
    }
    let mm = joint.bolt_diameter * 1.0e3;
    for (id, up, en, de) in [("smaller-bolt", false, "smaller", "kleiner"), ("larger-bolt", true, "larger", "größer")] {
        if let Some(next) = step(joint.bolt_diameter, up) {
            out.push(write(id.into(), format!("Ø{mm:.0} → Ø{:.0} mm ({en})", next * 1.0e3), format!("Ø{mm:.0} → Ø{:.0} mm ({de})", next * 1.0e3), path("boltDiameter"), Value::Number(next), None));
        }
    }
    out
}
//#endregion 🔖️Gestures

//#region 🔖️Focus
/// 🎯️ The member a signature window shows: the member the focus names, else the member of the joint the focus names, else the first member.
pub fn member_of<'a>(document: &'a En1993Snapshot, focus: Option<&str>) -> Option<&'a SteelMember> {
    let base = focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base));
    let by_id = base.and_then(|id| document.members.iter().find(|member| member.id == id));
    let by_joint = base.and_then(|id| document.joints.iter().find(|joint| joint.id == id)).and_then(|joint| document.members.iter().find(|member| member.id == joint.member_id));
    by_id.or(by_joint).or_else(|| document.members.first())
}

/// 🎯️ The joint a signature window shows: the joint the focus names, else the first joint of the member the focus names, else the first joint.
pub fn joint_of<'a>(document: &'a En1993Snapshot, focus: Option<&str>) -> Option<&'a SteelJoint> {
    let base = focus.map(|id| id.split_once(':').map_or(id, |(base, _)| base));
    let by_id = base.and_then(|id| document.joints.iter().find(|joint| joint.id == id));
    let of_member = base.and_then(|id| document.joints.iter().find(|joint| joint.member_id == id));
    by_id.or(of_member).or_else(|| document.joints.first())
}

/// 📈️ The diagrams of `entity` (a member or joint id) whose key (the part before `:` of the diagram id) is one of `keys`, in key order, taken from the diagrams of `member`.
pub fn entity_diagrams(document: &En1993Snapshot, report: &CheckReport, member: &str, entity: &str, keys: &[&str]) -> Vec<Diagram2d> {
    let all = memo_diagrams(crate::VARIANT, document, report, member, || diagrams(document, report, Some(member)));
    keys.iter().flat_map(|key| all.iter().filter(move |diagram| diagram.id.split_once(':').is_some_and(|(head, tail)| head == *key && tail == entity))).cloned().collect()
}
//#endregion 🔖️Focus

//#region 🔖️Window
/// 🧱️ The window kind of a signature window: a diagram window under its own id.
pub fn definition(role: &str, en: &str, de: &str, body_key: &str, icon: &str) -> WindowKindDefinition {
    WindowKindDefinition { id: visual_window_id(crate::VARIANT, role), ..diagram_window_definition(crate::VARIANT, LocalizedLabel::native(en, de), body_key, icon) }
}

fn gesture_args(gesture: &Gesture) -> UiAssemblyResult<UiValue> {
    let value = match &gesture.value {
        Value::Number(number) => UiValue::Number(*number),
        Value::Text(text) => ui_value_text(text)?,
    };
    action_args_map(vec![("path", ui_value_text(&gesture.path)?), ("value", value)])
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
    let rows = gestures.iter().map(|gesture| tree_item_with_action(format!("{body_key}.gesture.{}", gesture.id), norm_ui_label(row_label(gesture, locale))?, None, norm_action(controller_id, "setField", Some(gesture_args(gesture)?))?));
    PanelTreeBuilder::new(format!("{body_key}.lead").as_str())?.section(&format!("{body_key}.lead.gestures"), Some(norm_ui_label(chrome(title.0, title.1, locale))?), true, ui_node_list(rows)?)?.build()
}

/// 🪟️ The body of a signature window: the lead of gestures (editor only) above the diagrams with their table twins; `controller_id` is `None` in a read-only context, which drops the lead and keeps every marker row read-only.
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

