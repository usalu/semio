//! 💬️ Lowpoly play app commands — the engagement text input (`engagementInput`) and its typed-token
//! resolution into a real mesh-edit command (`engagementSubmit`).

use crate::{mesh_edit::bevel, mesh_edit::decimate, mesh_edit::dissolve, mesh_edit::extrude, mesh_edit::flip_faces, mesh_edit::inset, mesh_edit::loop_cut, mesh_edit::merge, mesh_edit::mirror, mesh_edit::snap, mesh_edit::subdivide, mesh_edit::triangulate};
use crate::operation::update_operation;
use semio_s_artifact_lowpoly_lowpoly_model::axes::{from_view, scale_from_view};
use crate::transform::{rotate_selection, scale_selection, translate_selection};
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{typed_transform, TypedTransform};
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetEngagementInputEdit};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[cfg(test)]
use serde::{Deserialize, Serialize};

/// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md. Local sync
/// mirror of `semio_plugin::engagement::engagement_token_matches`: that helper is `async fn`
/// per the U-program's R2 (every first-party framework fn), but `app_commands!` dispatch requires
/// every `handle` in this crate to stay a plain sync `fn` — and neither making `handle` async nor
/// bridging with `block_on` is available here (U1 explicitly forbids `block_on` on any wasm host
/// path). True when `raw` matches `command` in full, ignoring case and separators.
fn engagement_token_matches(raw: &str, command: &str) -> bool {
    let raw_bytes = raw.as_bytes();
    let mut raw_index = 0usize;
    let command_chars = command.chars().filter(|ch| ch.is_alphanumeric());
    for expected in command_chars {
        while raw_index < raw_bytes.len() {
            let ch = raw[raw_index..].chars().next().unwrap();
            if ch.is_alphanumeric() {
                break;
            }
            raw_index += ch.len_utf8();
        }
        let Some(actual) = raw[raw_index..].chars().next() else {
            return false;
        };
        if !actual.eq_ignore_ascii_case(&expected) {
            return false;
        }
        raw_index += actual.len_utf8();
    }
    let mut remainder_start = raw_index;
    while remainder_start < raw_bytes.len() {
        let ch = raw[remainder_start..].chars().next().unwrap();
        if ch.is_alphanumeric() || ch == '.' {
            break;
        }
        remainder_start += ch.len_utf8();
    }
    raw[remainder_start..].trim().is_empty()
}

//#region 🔖️EngagementInput
pub mod engagement_input {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "engagement-input")]
    pub struct EngagementInput {
        pub value: String,
    }

    pub fn handle(payload: &EngagementInput, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::config(vec![LowpolyConfigMutation::SetEngagementInput(SetEngagementInputEdit { value: payload.value.clone() })]))
    }
}
//#endregion 🔖️EngagementInput

//#region 🔖️EngagementSubmit
pub mod engagement_submit {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "engagement-submit")]
    pub struct EngagementSubmit {
        pub value: Option<String>,
    }

    /// 🧹️ A line that was understood is emptied in the same publication; any other text stays for the author to correct.
    pub fn handle(payload: &EngagementSubmit, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let Some(mut emit) = taken(payload, doc, cfg, ctx)? else { return Ok(Emit::default()) };
        emit.config_mutations.push(LowpolyConfigMutation::SetEngagementInput(SetEngagementInputEdit { value: String::new() }));
        Ok(emit)
    }

    fn taken(payload: &EngagementSubmit, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Option<Emit<LowpolyMutation, LowpolyConfigMutation>>, Fault> {
        const ENGAGEMENT_COMMANDS: &[&str] = &["extrude", "inset", "bevel", "loopCut", "subdivide", "triangulate", "mirror", "decimate", "flipFaces", "merge", "dissolve", "snap"];
        let Some(typed) = payload.value.as_deref().map(str::trim).filter(|value| !value.is_empty()) else {
            return Ok(None);
        };
        if let Ok(number) = typed.replace(',', ".").parse::<f32>() {
            return update_operation::handle(&update_operation::UpdateOperation { value: Some(number), segments: None, steps: None, origin: None, offset: None }, doc, cfg, ctx).map(Some);
        }
        if let Some(transform) = typed_transform(typed) {
            let moved = match transform {
                TypedTransform::Move(offset) => {
                    let [dx, dy, dz] = from_view(offset);
                    translate_selection::handle(&translate_selection::TranslateSelection { dx, dy, dz, mode: None, ids: None }, doc, cfg, ctx)
                }
                TypedTransform::Turn { axis, radians } => {
                    let [ax, ay, az] = from_view(axis);
                    rotate_selection::handle(&rotate_selection::RotateSelection { ax, ay, az, angle: radians, mode: None, ids: None }, doc, cfg, ctx)
                }
                TypedTransform::Scale(factor) => {
                    let [sx, sy, sz] = scale_from_view(factor);
                    scale_selection::handle(&scale_selection::ScaleSelection { sx, sy, sz, scale_frame: None, mode: None, ids: None }, doc, cfg, ctx)
                }
            };
            return moved.map(Some);
        }
        let Some(&resolved) = ENGAGEMENT_COMMANDS.iter().find(|candidate| engagement_token_matches(typed, candidate)) else {
            return Ok(None);
        };
        let ran = match resolved {
            "extrude" => extrude::handle(&extrude::Extrude { extrude_distance: None }, doc, cfg, ctx),
            "inset" => inset::handle(&inset::Inset { inset_amount: None }, doc, cfg, ctx),
            "bevel" => bevel::handle(&bevel::Bevel { bevel_amount: None, bevel_segments: None }, doc, cfg, ctx),
            "loopCut" => loop_cut::handle(&loop_cut::LoopCut { loop_cuts: None }, doc, cfg, ctx),
            "subdivide" => subdivide::handle(&subdivide::Subdivide {}, doc, cfg, ctx),
            "triangulate" => triangulate::handle(&triangulate::Triangulate {}, doc, cfg, ctx),
            "mirror" => mirror::handle(&mirror::Mirror { axis: None }, doc, cfg, ctx),
            "decimate" => decimate::handle(&decimate::Decimate { decimate_ratio: None }, doc, cfg, ctx),
            "flipFaces" => flip_faces::handle(&flip_faces::FlipFaces { face_ids: Vec::new(), object_id: None, mesh_revision: None }, doc, cfg, ctx),
            "merge" => merge::handle(&merge::Merge {}, doc, cfg, ctx),
            "dissolve" => dissolve::handle(&dissolve::Dissolve {}, doc, cfg, ctx),
            "snap" => snap::handle(&snap::Snap {}, doc, cfg, ctx),
            _ => return Ok(None),
        };
        ran.map(Some)
    }
}
//#endregion 🔖️EngagementSubmit

//#region 🧪️Tests
//#endregion 🧪️Tests
