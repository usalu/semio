//! 🔤️ In-place text editing: the window-owned draft of one text, the overlay it publishes and the single edit it commits.

use super::*;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_draw_drawing_model::affine::{drawing_matrix_to_transform, drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_model::create_drawing_text_layer;
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
use semio_s_artifact_draw_drawing_model::typography::{DrawingTextTypography, TextAlignment};
use semio_ui_scene::{TextOverlay, TextOverlayActions, TextOverlayAlign, TextOverlayEscape, TextOverlayStyle};
use semio_s_artifact_draw_drawing_model::DrawingTextBody;
use semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathBaseline;
use semio_s_artifact_draw_drawing_scene::text::{draft_text_on_path, layout_draft_text, DraftTextLayout, DRAFT_TEXT_BYTES};

/// 📏️ The font size of a freshly placed text.
pub const DRAWING_TEXT_EDIT_SIZE: f64 = 24.0;

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// 📝️ What one window is typing: an existing layer (`layer_id`) or a text that does not exist yet.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingTextEdit {
    pub id: String,
    pub label: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    pub transform: [f64; 6],
    pub size: f64,
    pub font_family: DrawingFontFamily,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub typography: Option<DrawingTextTypography>,
    pub color: [f64; 4],
    pub value: String,
    pub original: String,
}

impl DrawingTextEdit {
    /// 📖️ The draft a window transient holds, `None` when nothing is being typed.
    pub fn read(source: &str) -> Option<Self> {
        if source.is_empty() {
            return None;
        }
        semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
    }

    pub fn write(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }

    /// 🖋️ The draft laid out by the paragraph engine; a refusal names why it cannot be shown.
    pub fn layout(&self) -> Result<DraftTextLayout, Fault> {
        layout_draft_text(&self.value, self.font_family, self.typography, self.size).map_err(|_| if self.value.len() > DRAFT_TEXT_BYTES { Fault::from("drawing.text.too-long") } else { Fault::from("drawing.text.layout-unavailable") })
    }

    /// 🛤️ [`layout`](Self::layout) standing where the committed text will: on its path when the edited layer follows one.
    pub fn placed_layout(&self, document: &DrawingSnapshot) -> Result<DraftTextLayout, Fault> {
        let straight = self.layout()?;
        let placed = self.layer_id.as_deref().and_then(|id| {
            let (text, _) = editable_text(document, id)?;
            let baseline = TextPathBaseline::of(document, id)?;
            Some(draft_text_on_path(&straight, &baseline.line, &baseline.path, [text.x, text.y], self.size))
        });
        Ok(placed.unwrap_or(straight))
    }

    /// 🔤️ The overlay record of the canvas meta layer with the engine's line stops; `closing` once the edited layer can no longer be edited.
    pub fn overlay(&self, document: &DrawingSnapshot, layout: Option<&DraftTextLayout>) -> DslValue {
        let typography = self.typography.unwrap_or_default();
        ToValue::to_value(&TextOverlay {
            id: self.id.clone(),
            value: self.value.clone(),
            transform: self.transform,
            width: typography.box_width,
            style: TextOverlayStyle {
                font_family: self.font_family.catalog_family().into(),
                font_size: self.size,
                line_height: typography.line_height_or_default(),
                letter_spacing: typography.letter_spacing_or_default(),
                color: self.color,
                align: match typography.alignment() {
                    TextAlignment::Start => TextOverlayAlign::Start,
                    TextAlignment::Center => TextOverlayAlign::Center,
                    TextAlignment::End => TextOverlayAlign::End,
                },
                italic: typography.italic_or_default() && self.font_family.has_italic(),
                bold: typography.weight_or_default() == 700,
            },
            label: self.label.clone(),
            escape: TextOverlayEscape::Commit,
            lines: layout.map(|layout| layout.lines.clone()).unwrap_or_default(),
            closing: self.layer_id.as_deref().is_some_and(|id| editable_text(document, id).is_none()),
            limit: Some(DRAFT_TEXT_BYTES as u32),
            live: false,
            revision: 0,
            actions: TextOverlayActions { input: "textEditInput".into(), commit: "textEditCommit".into(), cancel: "textEditCancel".into(), chords: Vec::new() },
        })
    }
}

/// ✍️ The text layer `id` with its world matrix, `None` unless it exists and is visible and unlocked through its whole ancestry.
pub fn editable_text<'a>(document: &'a DrawingSnapshot, id: &str) -> Option<(&'a DrawingTextBody, [f64; 6])> {
    fn visit<'a>(layers: &'a PagedList<DrawingLayerNode, { usize::MAX }>, id: &str, parent: [f64; 6]) -> Option<(&'a DrawingTextBody, [f64; 6])> {
        for layer in layers {
            let base = layer_base(layer);
            if !base.visible || base.locked {
                continue;
            }
            let matrix = multiply(parent, drawing_transform_to_matrix(&base.transform));
            match layer {
                DrawingLayerNode::Text(text) if base.id.eq_str(id) => return Some((text, matrix)),
                DrawingLayerNode::Group(group) => {
                    if let Some(found) = visit(&group.children, id, matrix) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }
    visit(&document.layers, id, IDENTITY)
}

fn draft_id(operation: &AppOperationContext) -> String {
    format!("text-{}-{}-{}", operation.app_instance_id, operation.operation_id, operation.generation)
}

impl DrawingSession {
    pub fn text_edit(&self) -> Option<DrawingTextEdit> {
        DrawingTextEdit::read(&self.window_transient.text_edit)
    }

    /// ✏️ Opens the text layer `layer_id` for editing; `false` when it is not an editable text, a refusal when it cannot be laid out.
    pub fn begin_text_edit(&mut self, document: &DrawingSnapshot, layer_id: &str, operation: &AppOperationContext) -> Result<bool, Fault> {
        let Some((text, matrix)) = editable_text(document, layer_id) else { return Ok(false) };
        let color = match text.base.attributes.fill.as_ref() {
            Some(FillStyle::Solid { color }) => *color,
            _ => [0.0, 0.0, 0.0, 1.0],
        };
        let value = text.content.to_string_owner();
        let edit = DrawingTextEdit {
            id: draft_id(operation),
            label: self.labels.text_content.as_str().into(),
            layer_id: Some(layer_id.into()),
            transform: multiply(matrix, [1.0, 0.0, 0.0, 1.0, text.x, text.y]),
            size: text.size,
            font_family: text.font_family,
            typography: text.typography,
            color,
            original: value.clone(),
            value,
        };
        edit.layout()?;
        self.window_transient.text_edit = edit.write();
        Ok(true)
    }

    /// 🆕️ Opens an empty draft: a box of `width` with its top-left corner at `origin`, else point text centred on `origin`'s line.
    pub fn place_text(&mut self, origin: [f64; 2], width: Option<f64>, operation: &AppOperationContext) {
        let top = if width.is_some() { origin[1] } else { origin[1] - DRAWING_TEXT_EDIT_SIZE * semio_s_artifact_draw_drawing_model::typography::DEFAULT_TEXT_LINE_HEIGHT / 2.0 };
        let edit = DrawingTextEdit {
            id: draft_id(operation),
            label: self.labels.text_content.as_str().into(),
            layer_id: None,
            transform: [1.0, 0.0, 0.0, 1.0, origin[0], top],
            size: DRAWING_TEXT_EDIT_SIZE,
            font_family: DrawingFontFamily::Anta,
            typography: width.map(|width| DrawingTextTypography { box_width: Some(width), ..Default::default() }),
            color: [0.0, 0.0, 0.0, 1.0],
            value: String::new(),
            original: String::new(),
        };
        self.window_transient.text_edit = edit.write();
    }

    /// ↩️ Enter or a double click: a selected text opens for editing under a picking tool, anything else finishes the draft.
    pub fn finish_draft_or_edit_text(&mut self, base: DrawingToolBase) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        if self.tool.matches("cropping") {
            return self.step(canvas_tool::Event::CommitCrop);
        }
        if !self.drafting() && matches!(self.active_utility_id.as_str(), "selectMarquee" | "selectLasso" | "selectDirect" | "transformMove" | "text") {
            if let ([layer_id], Some(operation)) = (self.interaction.ids.as_slice(), base.operation.as_ref()) {
                let layer_id = layer_id.clone();
                if let Some(draft) = DrawingCropDraft::enter(&base.document, &layer_id) {
                    return self.step(canvas_tool::Event::Crop(draft));
                }
                if self.begin_text_edit(&base.document, &layer_id, operation)? {
                    return Ok(Emit::default());
                }
                if matches!(self.active_utility_id.as_str(), "selectMarquee" | "selectLasso" | "selectDirect") && matches!(semio_s_artifact_draw_drawing_model::find_drawing_layer(&base.document, &layer_id), Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(_))) && !semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(&base.document, &layer_id) {
                    let window_id = self.window_id.clone().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.gesture.window"), "drawing canvas window is not addressed"))?;
                    return Ok(Emit::effect(Effect::SetActiveUtility { window_id, utility_id: "editNodes".into() }));
                }
            }
        }
        self.finish_draft(base)
    }

    /// ⌨️ The document-preview half of typing: remembers the value of the open draft `id`.
    pub fn input_text_edit(&mut self, id: &str, value: &str) -> Result<(), Fault> {
        if let Some(mut edit) = self.text_edit().filter(|edit| edit.id == id) {
            edit.value = value.into();
            edit.layout()?;
            self.window_transient.text_edit = edit.write();
        }
        Ok(())
    }

    pub fn cancel_text_edit(&mut self, id: &str) {
        if self.text_edit().is_some_and(|edit| edit.id == id) {
            self.window_transient.text_edit.clear();
        }
    }

    /// ✅️ Ends the draft `id` as at most one edit: `update-text` on its layer, else one new text layer — also when the edited
    /// layer was removed or locked meanwhile, so typed text is never dropped. Unchanged or blank new text yields nothing.
    pub fn commit_text_edit(&mut self, document: &DrawingSnapshot, operation: Option<&AppOperationContext>, id: &str, value: &str) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let Some(edit) = self.text_edit().filter(|edit| edit.id == id) else { return Ok(Emit::default()) };
        let value = value.replace("\r\n", "\n");
        if value.len() > DRAFT_TEXT_BYTES {
            return Err(Fault::from("drawing.text.too-long"));
        }
        self.window_transient.text_edit.clear();
        if let Some(layer_id) = edit.layer_id.as_deref() {
            if value == edit.original {
                return Ok(Emit::default());
            }
            if let Some((text, _)) = editable_text(document, layer_id) {
                return Ok(Emit::mutations(vec![semio_s_artifact_draw_drawing_style::update_text::mutation::update_text(layer_id.into(), value.as_str().into(), text.size, text.font_family, text.typography)]));
            }
        }
        if value.trim().is_empty() {
            return Ok(Emit::default());
        }
        let displaced = edit.layer_id.is_some();
        let operation = operation.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing text lacks original operation admission"))?;
        let identity = self.with_identity_control(|control| crate::prepare_identity(document, "text", operation, control))?;
        let mut layer = create_drawing_text_layer(identity, "");
        if let DrawingLayerNode::Text(text) = &mut layer {
            let [a, b, c, d, x, y] = edit.transform;
            if [a, b, c, d] == [1.0, 0.0, 0.0, 1.0] {
                (text.x, text.y) = (x, y);
            } else {
                text.base.transform = drawing_matrix_to_transform(edit.transform);
            }
            text.content = value.as_str().into();
            text.size = edit.size;
            text.font_family = edit.font_family;
            text.typography = edit.typography;
            text.base.attributes.fill = Some(FillStyle::Solid { color: edit.color });
        }
        let mutations = vec![semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(document.layers.len()), layer)];
        let mut effects = created_layer_effects(&mutations);
        if self.window_config.keep_tool_active {
            effects.retain(|effect| !matches!(effect, Effect::SetActiveTool { .. }));
        }
        let mut emit = Emit::mutations(mutations);
        emit.effects.extend(effects);
        if displaced {
            emit.effects.push(Effect::Notify { message: self.labels.text_layer_unavailable.as_str().to_owned() });
        }
        Ok(emit)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
