//! 🔤️ Bold and italic of the selected texts, only with faces their fonts ship: nothing is ever emboldened or slanted by the program.
use semio_plugin::Fault;
use semio_s_artifact_draw_drawing_model::typography::{BOLD_TEXT_WEIGHT, DEFAULT_TEXT_WEIGHT};
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_style::update_text::mutation::update_text;

pub const OPERATIONS: [&str; 2] = ["toggleBold", "toggleItalic"];

/// 🎚️ Switches the style on for every selected text, or off when all already have it; one text without the face refuses all.
pub fn plan(selected: &[&DrawingLayerNode], operation: &str) -> Result<Vec<DrawingMutation>, Fault> {
    let texts = selected.iter().filter_map(|layer| match layer { DrawingLayerNode::Text(text) => Some((*layer, text, text.typography.unwrap_or_default())), _ => None }).collect::<Vec<_>>();
    if texts.is_empty() { return Err(Fault::from("drawing.text.style-needs-text")); }
    let bold = operation == "toggleBold";
    let on = !texts.iter().all(|(_, _, typography)| if bold { typography.weight_or_default() == BOLD_TEXT_WEIGHT } else { typography.italic_or_default() });
    let mut mutations = Vec::new();
    for (layer, text, mut typography) in texts {
        let before = typography;
        if bold { typography.weight = Some(if on { BOLD_TEXT_WEIGHT } else { DEFAULT_TEXT_WEIGHT }); } else { typography.italic = Some(on); }
        if !text.font_family.has_face(typography.weight_or_default(), typography.italic_or_default()) {
            return Err(Fault::from(if bold { "drawing.text.no-bold-face" } else { "drawing.text.no-italic-face" }));
        }
        if typography.canonical() != before.canonical() {
            mutations.push(update_text(layer_base(layer).id.clone(), text.content.clone(), text.size, text.font_family, typography.canonical()));
        }
    }
    Ok(mutations)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
