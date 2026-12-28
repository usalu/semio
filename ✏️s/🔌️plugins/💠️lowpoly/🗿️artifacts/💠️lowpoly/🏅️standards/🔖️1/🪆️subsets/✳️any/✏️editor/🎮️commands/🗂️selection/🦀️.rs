//! 🗂️ Lowpoly play app commands — view state genuinely outside the "mesh" interaction domain: active
//! object and active paint layer. All config-only (never a document operation).
//!
//! 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `SetSelection`/`ToggleSelectionKind`/
//! `ToggleSelectionTarget`/`SetSelectionMethod`/`SetSelectionModeDefault` are DELETED — the framework's
//! injected `interactionSelect`/`setSelectionMode`/`setInteractionGranularity` verbs (declared via
//! `AppBuilder::interaction`) now own the mesh domain's selection/granularity/mode entirely; see
//! `🧭️view/🦀️.rs`'s `🔖️MeshDomain` region for the target-id/selection-resolution boundary.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActiveObjectEdit, SetActivePaintLayerEdit};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
use semio_s_artifact_lowpoly_lowpoly_view::{document_object_row_id, utility_param_f32, utility_params_value, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_framework_3d::mesh::operations::{self, MeshFault, MeshSelection, SimilarBy};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️SetActiveObject
pub mod set_active_object {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "set-active-object")]
    pub struct SetActiveObject {
        pub object_id: String,
    }

    pub fn handle(payload: &SetActiveObject, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        if doc.snapshot.objects.iter().any(|object| object.id == payload.object_id) {
            Ok(Emit::config(vec![LowpolyConfigMutation::SetActiveObject(SetActiveObjectEdit { object_id: payload.object_id.clone() })]))
        } else {
            Ok(Emit::default())
        }
    }
}
//#endregion 🔖️SetActiveObject

//#region 🔖️SetActivePaintLayer
pub mod set_active_paint_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "set-active-paint-layer")]
    pub struct SetActivePaintLayer {
        pub layer_index: u32,
    }

    pub fn handle(payload: &SetActivePaintLayer, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::config(vec![LowpolyConfigMutation::SetActivePaintLayer(SetActivePaintLayerEdit { value: payload.layer_index })]))
    }
}
//#endregion 🔖️SetActivePaintLayer

//#region 🔖️Elements
/// 🎯️ One selection command over the elements of the active object; at object granularity `none` and `invert` work on
/// the object list. Selecting everything is the framework's own verb over `interaction_topology`.
macro_rules! selection_command {
    ($module:ident, $name:ident, $keyword:literal, $kind:expr) => {
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name {}

            pub fn handle(_payload: &$name, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
                choose($kind, doc.snapshot, cfg.snapshot, ctx)
            }
        }
    };
}

/// 🧭️ Which selection a selection command builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionKind {
    None,
    Invert,
    Grow,
    Shrink,
    Loop,
    Ring,
    Linked,
    Similar,
}

selection_command!(select_none, SelectNone, "select-none", SelectionKind::None);
selection_command!(select_invert, SelectInvert, "select-invert", SelectionKind::Invert);
selection_command!(select_grow, SelectGrow, "select-grow", SelectionKind::Grow);
selection_command!(select_shrink, SelectShrink, "select-shrink", SelectionKind::Shrink);
selection_command!(select_loop, SelectLoop, "select-loop", SelectionKind::Loop);
selection_command!(select_ring, SelectRing, "select-ring", SelectionKind::Ring);
selection_command!(select_linked, SelectLinked, "select-linked", SelectionKind::Linked);
selection_command!(select_similar, SelectSimilar, "select-similar", SelectionKind::Similar);

fn choose_objects(kind: SelectionKind, snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let snapshot = &*semio_s_artifact_lowpoly_lowpoly_view::visible_snapshot(snapshot, config);
    let held = ctx.selected_object_ids();
    let ids: Vec<&str> = match kind {
        SelectionKind::None => Vec::new(),
        SelectionKind::Invert => snapshot.objects.iter().map(|object| object.id.as_str()).filter(|id| !held.iter().any(|h| h == *id)).collect(),
        _ => return Err(LowpolyFaultKind::SelectionEmpty.fault("this selection works on vertices, edges or faces")),
    };
    let targets: Vec<serde_json::Value> = ids.into_iter().map(|id| serde_json::json!({ "granularity": MESH_GRANULARITY_OBJECT, "id": document_object_row_id(id) })).collect();
    let effect = Effect::DispatchAction {
        req: RequestId(1_304),
        action: semio_framework::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({ "domainId": MESH_INTERACTION_DOMAIN, "targets": serde_json::Value::Array(targets).to_string(), "merge": "replace", "method": "pick" })),
        delay_ms: 0,
    };
    let mut emit = Emit::default();
    emit.effects.push(effect);
    Ok(emit)
}

/// 🕹️ Computes the new element selection with the kernel and publishes it to the mesh domain.
fn choose(kind: SelectionKind, snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let selection = crate::mesh_edit::component_selection(ctx.current_selection());
    if selection == MeshSelection::All {
        return choose_objects(kind, snapshot, config, ctx);
    }
    if kind == SelectionKind::None {
        let mut emit = Emit::default();
        emit.effects.push(crate::mesh_edit::select_targets(&[]));
        return Ok(emit);
    }
    let refused = |fault: MeshFault| LowpolyFaultKind::of_mesh(fault).fault(fault.code());
    let mut selections = Vec::new();
    for (object_id, selected) in crate::mesh_edit::component_targets(snapshot, config, ctx)? {
        let object = snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(object_id.clone()))?;
        let mesh = cached_mesh(object)?;
        let mesh = mesh.halfedge.as_ref();
        let selection = crate::mesh_edit::component_selection(&selected);
        let next = match kind {
            SelectionKind::None => unreachable!(),
            SelectionKind::Invert => operations::invert_selection(mesh, &selection).map_err(refused)?,
            SelectionKind::Grow => operations::grow(mesh, &selection).map_err(refused)?,
            SelectionKind::Shrink => operations::shrink(mesh, &selection).map_err(refused)?,
            SelectionKind::Loop => operations::loop_selection(mesh, &selection).map_err(refused)?,
            SelectionKind::Ring => operations::ring_selection(mesh, &selection).map_err(refused)?,
            SelectionKind::Linked => operations::linked(mesh, &selection).map_err(refused)?,
            SelectionKind::Similar => {
                let angle = utility_param_f32(&utility_params_value(config), "selectAngle", 0.0);
                operations::select_similar(mesh, &selection, if angle > 0.0 { SimilarBy::Angle(angle.to_radians()) } else { SimilarBy::Normal }).map_err(refused)?
            }
        };
        selections.push((object_id, next));
    }
    let mut emit = Emit::default();
    emit.effects.push(crate::mesh_edit::select_targets(&selections));
    Ok(emit)
}
//#endregion 🔖️Elements

//#region 🧪️Tests
#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySelection};

    #[test]
    fn component_targets_preserve_both_object_selections() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️multi-object.json")).unwrap();
        let objects = fixture["objects"].as_array().unwrap().iter().map(|row| LowpolyObject {
            id: row["id"].as_str().unwrap().into(), name: String::new(), transform: Default::default(), smooth_shading: false,
            mesh: None, paint_layers: Vec::new(), texture_size: None, mesh_content: String::new(), mesh_state: None,
        }).collect();
        let snapshot = LowpolySnapshot { objects, ..Default::default() };
        let mut scratch = LowpolyScratch::default();
        scratch.set_selection_object_id(Some(fixture["active"].as_str().unwrap().into()));
        scratch.set_current_selection(LowpolySelection {
            mode: fixture["granularity"].as_str().unwrap().into(), ids: vec![2],
            keys: fixture["keys"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().into()).collect(),
            ..Default::default()
        });
        let targets = crate::mesh_edit::component_targets(&snapshot, &LowpolyConfig::default(), &scratch).unwrap();
        assert_eq!(targets.iter().map(|(id, selection)| (id.as_str(), selection.ids.as_slice())).collect::<Vec<_>>(), vec![("a", &[0][..]), ("b", &[2][..])]);
        assert_eq!(choose(SelectionKind::None, &snapshot, &LowpolyConfig::default(), &scratch).unwrap().effects.len(), 1);
    }
}
//#endregion 🧪️Tests
