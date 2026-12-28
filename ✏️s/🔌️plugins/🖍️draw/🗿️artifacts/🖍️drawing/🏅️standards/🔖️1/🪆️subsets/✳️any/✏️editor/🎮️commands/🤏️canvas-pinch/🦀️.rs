//! 🤏️ Drawing play app command `canvas-pinch`: two fingers on the selection. The shared canvas sends the document motion
//! since touch-down; moves preview it, the end commits it as one edit and a cancel drops it. An edit too large for a shared
//! drawing is refused at the first move, before anything is previewed.

use crate::{admit_edit, appearance_leaves, drawing_selection_targets, DrawingSelectionTargets, DrawingSession};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_geometry::similarity_parts::{similarity_parts, SimilarityParts};
use semio_s_artifact_draw_drawing_geometry::transform_panel::panel_options;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_transform::drag_layers::mutation::drag_layers;
use semio_s_artifact_draw_drawing_transform::rotate_layers::mutation::rotate_layers;
use semio_s_artifact_draw_drawing_transform::scale_layers::mutation::scale_layers;

/// ⚖️ A scaling motion, so that the first move measures the edit with every operation the end can publish.
const LARGEST: [f64; 6] = [2.0, 0.0, 0.0, 2.0, 1.0, 1.0];

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-pinch")]
pub struct CanvasPinch {
    /// 🧮️ `[a, b, c, d, e, f]` in document units since touch-down.
    pub matrix: Vec<f64>,
    #[value(default)]
    pub scale: f64,
    #[value(default)]
    pub turn: f64,
    /// 🚦️ `move`, `end` or `cancel`.
    pub phase: String,
}

impl CanvasPinch {
    /// 🧮️ The matrix, `None` unless it has six entries.
    pub fn motion(&self) -> Option<[f64; 6]> {
        self.matrix.as_slice().try_into().ok()
    }
}

pub fn handle(payload: &CanvasPinch, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let ids = session.interaction.ids.clone();
    let moving = matches!(payload.phase.as_str(), "move" | "end");
    let targets = match moving.then(|| drawing_selection_targets(doc.snapshot, false, &ids, &[], [0.0, 0.0])).transpose()? {
        Some((Some(DrawingSelectionTargets::Layers(targets)), _)) => Some(targets),
        _ => None,
    };
    let (Some(matrix), Some(targets)) = (payload.motion(), targets) else {
        session.preview_pinch(None);
        return Ok(Emit::default());
    };
    let Some(parts) = similarity_parts(matrix) else {
        session.preview_pinch(None);
        return Ok(Emit::default());
    };
    let names = targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>();
    let scaling = panel_options(session.interaction.options.iter().map(String::as_str)).scale;
    let edit = |matrix: [f64; 6], parts: SimilarityParts| {
        let mut leaves: Vec<DrawingMutation> = Vec::new();
        if (parts.scale - 1.0).abs() > 1e-9 {
            leaves.push(scale_layers(targets.clone(), 0.0, 0.0, parts.scale, parts.scale));
        }
        if parts.angle.abs() > 1e-9 {
            leaves.push(rotate_layers(targets.clone(), 0.0, 0.0, parts.angle));
        }
        if parts.offset != [0.0, 0.0] {
            leaves.push(drag_layers(targets.clone(), parts.offset[0], parts.offset[1]));
        }
        leaves.extend(appearance_leaves(doc.snapshot, &names, matrix, scaling));
        leaves
    };
    if payload.phase == "move" {
        match session.pinch.as_ref().map(|(held, _)| held.is_empty()) {
            Some(true) => return Ok(Emit::default()),
            Some(false) => {}
            None => {
                if let Err(fault) = admit_edit(&edit(LARGEST, SimilarityParts { scale: 2.0, angle: 1.0, offset: [1.0, 1.0] })) {
                    session.preview_pinch(Some((Vec::new(), matrix)));
                    return Err(fault);
                }
            }
        }
        session.preview_pinch(Some((names, matrix)));
        return Ok(Emit::default());
    }
    session.preview_pinch(None);
    let leaves = edit(matrix, parts);
    admit_edit(&leaves)?;
    Ok(if leaves.is_empty() { Emit::default() } else { Emit::mutations(leaves) })
}

impl DrawingSession {
    /// 👻️ What the two fingers would do; `None` drops it.
    pub fn preview_pinch(&mut self, motion: Option<(Vec<String>, [f64; 6])>) {
        if self.pinch != motion {
            self.pinch = motion;
            self.preview_seq = self.preview_seq.wrapping_add(1);
        }
    }
}
