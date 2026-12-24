//! 👻️ The ghost of a pick, select or ready step whose display items draw nothing: the outlines of what the step
//! already holds, else of everything it could take. A step is never prompted in words alone.

use super::display::{point_value, preview_item, ViewportPreview};
use super::scene::OperandKind;
use super::{CadEngagementScratch, Compiled, SceneIndex};
use semio_framework_value::DslValue;

/// 🧮️ The most segments one ghost draws, so that a large scene stays responsive under the pointer.
pub const MAXIMUM_GHOST_SEGMENTS: usize = 256;

/// 🎯️ Whether an operand of `kind` can answer a pick of the selection kind `accept`, itself or through one of its parts.
fn offers(kind: OperandKind, accept: &str) -> bool {
    match accept {
        "wire" => kind == OperandKind::Curve,
        "face" | "shell" => kind != OperandKind::Curve,
        "solid" => kind == OperandKind::Solid,
        _ => true,
    }
}

/// 🧷️ The scene objects a context value names, in the order it names them.
fn named<'a>(value: &'a DslValue, index: &SceneIndex, found: &mut Vec<&'a str>) {
    match value {
        DslValue::String(text) => {
            let object = text.split('#').next().unwrap_or(text);
            if !index.outline(object).is_empty() && !found.contains(&object) {
                found.push(object);
            }
        }
        DslValue::Array(items) => items.iter().for_each(|item| named(item, index, found)),
        DslValue::Object(fields) => fields.iter().for_each(|(_, item)| named(item, index, found)),
        _ => {}
    }
}

fn outlines<'a>(index: &SceneIndex, ids: impl IntoIterator<Item = &'a str>, role: &str, preview: &mut ViewportPreview) {
    let role = Some(role.to_string());
    let segments = ids.into_iter().flat_map(|id| index.outline(id)).take(MAXIMUM_GHOST_SEGMENTS);
    preview.items.extend(segments.map(|&(from, to)| preview_item("segment", &role, None, [("from", point_value(from)), ("to", point_value(to))])));
}

/// 👻️ Adds the ghost to `preview` where the state picks, selects or confirms and nothing else is drawn.
pub(crate) fn draw(compiled: &Compiled<'_>, session: &CadEngagementScratch, preview: &mut ViewportPreview) {
    let Some(state) = compiled.state(&session.state) else { return };
    let takes = state.selection.is_some() || state.on.iter().any(|handler| handler.event == "confirm" || handler.event == "selection.changed");
    let drawn = preview.items.iter().any(|item| item.get("kind").and_then(DslValue::as_str) != Some("pointer-axis"));
    let Some(index) = session.scene.0.as_deref().filter(|_| takes && !drawn) else { return };
    let mut keys: Vec<&String> = session.context.0.keys().collect();
    keys.sort();
    let mut held = Vec::new();
    keys.iter().filter_map(|key| session.context.0.get(*key)).for_each(|value| named(value, index, &mut held));
    if !held.is_empty() {
        outlines(index, held, "preview", preview);
        return;
    }
    let Some(selection) = state.selection.as_ref() else { return };
    let candidates = index.operands().filter(|(_, kind)| selection.accept.is_empty() || selection.accept.iter().any(|accept| offers(*kind, accept))).map(|(id, _)| id);
    outlines(index, candidates, "ghost", preview);
}
