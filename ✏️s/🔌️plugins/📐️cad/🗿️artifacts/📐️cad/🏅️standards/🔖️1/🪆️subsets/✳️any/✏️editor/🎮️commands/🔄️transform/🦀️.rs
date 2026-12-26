//! 🔄️ CAD play app commands — rigid transforms on the current selection plus the declarative model-definition transformations.
//!
//! 🧭️ Each gesture is ONE transform-tool transaction (`crate::editor::cad::modes::edit::tools::transform`): the
//! relative `drag-`/`rotate-`/`scale-elements` child leaf per touched pane, landed on that pane's composed
//! `s.stdio.semio@v1/model` child (design §20.15), so the gumball drag persists, both world windows re-render, and history
//! edits the drag's own inputs.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_kit::CadDispatchCtx;
use semio_s_artifact_cad_cad_transform::{cad_pane_models, cad_transform_tool_emit, CadToolEntry, CadTransformRecord};
use semio_s_artifact_cad_cad_model::geometry::cad_object_from_model_element;
use semio_framework::kernel::Effect;
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_cad_cad_kit::{apply_transformation_entries, cad_targets};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Motion
/// 🔒️ One rigid motion of `ids` as a transform-tool transaction. A locked object, or one on a locked layer, stays where it
/// is: the others move and a notice says how many stayed; a motion of locked objects alone is refused.
fn moved(doc: &ArtifactView<'_, CadSnapshot>, ctx: &CadDispatchCtx, verb: &str, ids: Vec<String>, entry: impl FnOnce(Vec<String>) -> CadTransformRecord) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let models = cad_pane_models(doc.snapshot, &doc.children);
    let named: std::collections::HashSet<&str> = ids.iter().chain(&ctx.interaction.ids).map(String::as_str).collect();
    let held: std::collections::HashSet<String> = models.0.iter().flat_map(|(_, _, model)| &model.elements).filter(|element| named.contains(element.id.as_str())).map(cad_object_from_model_element).filter(|object| object.locked || doc.snapshot.layers.iter().any(|layer| layer.locked && object.styling.layer.as_ref() == Some(&layer.id))).map(|object| object.id).collect();
    let movable: Vec<String> = ids.into_iter().filter(|id| !held.contains(id)).collect();
    if movable.is_empty() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.object.locked"), "every object to move is locked"));
    }
    let mut emit = cad_transform_tool_emit(doc, verb, vec![CadToolEntry::Transform(entry(movable))]);
    if let Some(view) = ctx.view_state.as_ref().filter(|_| !held.is_empty() && !emit.child_preparations.is_empty()) {
        let text = LocalizedLabel::native(&format!("{} locked object(s) stayed where they are.", held.len()), &format!("{} gesperrte(s) Objekt(e) bleiben an Ort und Stelle.", held.len()));
        emit.effects.push(Effect::Notify { message: text.resolve(view.terminology, view.locale).to_string() });
    }
    Ok(emit)
}
//#endregion 🔖️Motion

//#region 🔖️TranslateSelection
pub mod translate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "translate-selection")]
    pub struct TranslateSelection {
        pub object_ids: Vec<String>,
        pub dx: f64,
        pub dy: f64,
        pub dz: f64,
    }

    pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let ids = cad_targets(&cad_pane_models(doc.snapshot, &doc.children), &payload.object_ids, &ctx.interaction.ids)?;
        moved(doc, ctx, "translateSelection", ids, |ids| CadTransformRecord::drag(ids, [payload.dx, payload.dy, payload.dz]))
    }
}
//#endregion 🔖️TranslateSelection

//#region 🔖️RotateSelection
pub mod rotate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rotate-selection")]
    pub struct RotateSelection {
        pub object_ids: Vec<String>,
        pub ax: f64,
        pub ay: f64,
        pub az: f64,
        pub angle: f64,
    }

    pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let ids = cad_targets(&cad_pane_models(doc.snapshot, &doc.children), &payload.object_ids, &ctx.interaction.ids)?;
        moved(doc, ctx, "rotateSelection", ids, |ids| CadTransformRecord::rotate(ids, [payload.ax, payload.ay, payload.az], payload.angle))
    }
}
//#endregion 🔖️RotateSelection

//#region 🔖️ScaleSelection
pub mod scale_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "scale-selection")]
    pub struct ScaleSelection {
        pub object_ids: Vec<String>,
        pub sx: f64,
        pub sy: f64,
        pub sz: f64,
    }

    pub fn handle(payload: &ScaleSelection, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let ids = cad_targets(&cad_pane_models(doc.snapshot, &doc.children), &payload.object_ids, &ctx.interaction.ids)?;
        moved(doc, ctx, "scaleSelection", ids, |ids| CadTransformRecord::scale(ids, [payload.sx, payload.sy, payload.sz]))
    }
}
//#endregion 🔖️ScaleSelection

//#region 🔖️ApplyTransformation
pub mod apply_transformation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "apply-transformation")]
    pub struct ApplyTransformation {
        pub qid: String,
    }

    /// 🔄️ Bakes the bundled transformation into the target pane's model child; refused by name when no pane pair or asset
    /// yields entries (`apply_transformation_entries` is empty) — never an empty success.
    pub fn handle(payload: &ApplyTransformation, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let entries = apply_transformation_entries(doc.snapshot, &doc.children, &payload.qid);
        if entries.is_empty() {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.apply.transformation-unavailable"), format!("applyTransformation cannot bake \"{}\": this transformation has no source and target pane or bundled asset", payload.qid)).with_param("qid", payload.qid.as_str()));
        }
        Ok(cad_transform_tool_emit(doc, "applyTransformation", entries))
    }
}
//#endregion 🔖️ApplyTransformation
