//! 🗂️ CAD play app commands — the document's layers: add, rename, recolour, re-material, hide, lock, reorder and delete.
//! Assigning objects to a layer is `patchSelection` / `patchObject` with the field `layer`.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_inferences::next_cad_id;
use semio_s_artifact_cad_cad_kit::{assigned, snapshot_of, CadDispatchCtx};
use semio_s_artifact_cad_cad_model::snapshot::{cad_color, cad_material, CadLayer, CadSnapshot};
use semio_s_artifact_cad_cad_modes::windows::config::runtime_of;
use semio_s_artifact_cad_cad_mut_layers::change_layer_color::ChangeLayerColor;
use semio_s_artifact_cad_cad_mut_layers::change_layer_hidden::ChangeLayerHidden;
use semio_s_artifact_cad_cad_mut_layers::change_layer_locked::ChangeLayerLocked;
use semio_s_artifact_cad_cad_mut_layers::change_layer_material::ChangeLayerMaterial;
use semio_s_artifact_cad_cad_mut_layers::create_layer::CreateLayer;
use semio_s_artifact_cad_cad_mut_layers::delete_layer::DeleteLayer as DeleteLayerMutation;
use semio_s_artifact_cad_cad_mut_layers::rename_layer::RenameLayer as RenameLayerMutation;
use semio_s_artifact_cad_cad_mut_layers::reorder_layer::ReorderLayer;
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🔎️ The layer a verb addresses, if the document holds it.
fn addressed<'a>(document: &'a CadSnapshot, layer_id: &str) -> Option<&'a CadLayer> {
    document.layers.iter().find(|layer| layer.id == layer_id)
}

/// 🪜️ `mutation` alone when it changes something, else nothing.
fn emit_when(changes: bool, mutation: impl FnOnce() -> CadMutation) -> Emit<CadMutation, CadConfigMutation> {
    if changes { Emit::mutations(vec![mutation()]) } else { Emit::default() }
}

//#region 🔖️AddLayer
pub mod add_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-layer")]
    pub struct AddLayer {
        pub name: Option<String>,
    }

    pub fn handle(payload: &AddLayer, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut id = next_cad_id("layer");
        while addressed(doc.snapshot, &id).is_some() {
            id = next_cad_id("layer");
        }
        let layer = CadLayer { id: id.clone(), name: payload.name.clone().unwrap_or_default(), ..CadLayer::default() };
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        runtime.selected_node_ids = vec![id];
        let mut emit = Emit::mutations(vec![CadMutation::CreateLayer(CreateLayer { layer, index: None })]);
        emit.config_mutations = vec![snapshot_of(&runtime, cfg.snapshot)?];
        Ok(emit)
    }
}
//#endregion 🔖️AddLayer

//#region 🔖️RenameLayer
pub mod rename_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rename-layer")]
    pub struct RenameLayer {
        pub layer_id: String,
        pub value: String,
    }

    pub fn handle(payload: &RenameLayer, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let name = payload.value.trim();
        let changes = !name.is_empty() && addressed(doc.snapshot, &payload.layer_id).is_some_and(|layer| layer.name != name);
        Ok(emit_when(changes, || CadMutation::RenameLayer(RenameLayerMutation { layer_id: payload.layer_id.clone(), new_name: name.to_string() })))
    }
}
//#endregion 🔖️RenameLayer

//#region 🔖️SetLayerColor
pub mod set_layer_color {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-layer-color")]
    pub struct SetLayerColor {
        pub layer_id: String,
        pub value: String,
    }

    pub fn handle(payload: &SetLayerColor, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let color = match assigned(&payload.value) {
            Some(text) => match cad_color(&text) {
                Some(color) => Some(color),
                None => return Ok(Emit::default()),
            },
            None => None,
        };
        let changes = addressed(doc.snapshot, &payload.layer_id).is_some_and(|layer| layer.color != color);
        Ok(emit_when(changes, || CadMutation::ChangeLayerColor(ChangeLayerColor { layer_id: payload.layer_id.clone(), new_color: color.clone() })))
    }
}
//#endregion 🔖️SetLayerColor

//#region 🔖️SetLayerMaterial
pub mod set_layer_material {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-layer-material")]
    pub struct SetLayerMaterial {
        pub layer_id: String,
        pub value: String,
    }

    pub fn handle(payload: &SetLayerMaterial, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let material = assigned(&payload.value);
        if material.as_deref().is_some_and(|id| cad_material(id).is_none()) {
            return Ok(Emit::default());
        }
        let changes = addressed(doc.snapshot, &payload.layer_id).is_some_and(|layer| layer.material != material);
        Ok(emit_when(changes, || CadMutation::ChangeLayerMaterial(ChangeLayerMaterial { layer_id: payload.layer_id.clone(), new_material: material.clone() })))
    }
}
//#endregion 🔖️SetLayerMaterial

//#region 🔖️SetLayerFlag
/// 🙈️ `setLayerHidden{hidden}` — sets exactly the value its target carries, so a replayed click changes nothing.
pub mod set_layer_hidden {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-layer-hidden")]
    pub struct SetLayerHidden {
        pub layer_id: String,
        pub hidden: bool,
    }

    pub fn handle(payload: &SetLayerHidden, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let changes = addressed(doc.snapshot, &payload.layer_id).is_some_and(|layer| layer.hidden != payload.hidden);
        Ok(emit_when(changes, || CadMutation::ChangeLayerHidden(ChangeLayerHidden { layer_id: payload.layer_id.clone(), new_hidden: payload.hidden })))
    }
}

/// 🔒️ `setLayerLocked{locked}` — sets exactly the value its target carries, so a replayed click changes nothing.
pub mod set_layer_locked {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-layer-locked")]
    pub struct SetLayerLocked {
        pub layer_id: String,
        pub locked: bool,
    }

    pub fn handle(payload: &SetLayerLocked, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let changes = addressed(doc.snapshot, &payload.layer_id).is_some_and(|layer| layer.locked != payload.locked);
        Ok(emit_when(changes, || CadMutation::ChangeLayerLocked(ChangeLayerLocked { layer_id: payload.layer_id.clone(), new_locked: payload.locked })))
    }
}
//#endregion 🔖️SetLayerFlag

//#region 🔖️MoveLayer
pub mod move_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-layer")]
    pub struct MoveLayer {
        pub layer_id: String,
        pub offset: f64,
    }

    /// ↕️ Moves the layer `offset` positions, stopping at either end of the order.
    pub fn handle(payload: &MoveLayer, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let layers = &doc.snapshot.layers;
        let Some(from) = layers.iter().position(|layer| layer.id == payload.layer_id) else {
            return Ok(Emit::default());
        };
        let to = (from as f64 + payload.offset).clamp(0.0, (layers.len() - 1) as f64) as usize;
        Ok(emit_when(to != from, || CadMutation::ReorderLayer(ReorderLayer { layer_id: payload.layer_id.clone(), new_index: u32::try_from(to).unwrap_or(u32::MAX) })))
    }
}
//#endregion 🔖️MoveLayer

//#region 🔖️DeleteLayer
pub mod delete_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-layer")]
    pub struct DeleteLayer {
        pub layer_id: String,
    }

    pub fn handle(payload: &DeleteLayer, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let changes = addressed(doc.snapshot, &payload.layer_id).is_some();
        Ok(emit_when(changes, || CadMutation::DeleteLayer(DeleteLayerMutation { layer_id: payload.layer_id.clone() })))
    }
}
//#endregion 🔖️DeleteLayer
