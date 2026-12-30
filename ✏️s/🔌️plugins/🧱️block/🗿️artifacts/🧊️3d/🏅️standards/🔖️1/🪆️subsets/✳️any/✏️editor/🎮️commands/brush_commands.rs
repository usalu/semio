//! 🎮️ Related Block3D commands.

pub mod hover_surface {
//! 🖌️ 🖌️ Block 3D play app commands command — `hover-surface`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🎯️ Manifest action id `worldSurfaceHover`, wire key `hoverSurface` — the two diverge (unlike
/// every other row in this plugin), preserved verbatim from the pre-migration `#[dsl(key)]`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "hoverSurface")]
pub struct HoverSurface {
    pub window_id: String,
    pub object_id: String,
    pub position: [f64; 3],
    pub normal: [f64; 3],
}

pub fn handle(payload: &HoverSurface, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let _ = payload;
    Ok(Emit::default())
}

}

pub mod leave_surface {
//! 👋️ Block 3D play app command — `leave-surface`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🎯️ Manifest action id `worldSurfaceLeave`, wire key `leaveSurface` (from `app_commands!` alias).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
pub struct LeaveSurface {}

pub fn handle(_payload: &LeaveSurface, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::default())
}

}

pub mod place_vortex {
//! 📍️ Block 3D play app command — `place-vortex`: one surface click through the framework's one-step tool
//! (`Emit::tool_once`), ONE tool transaction of everything the click creates (design §22.32 of ticket
//! 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING).

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexTemplate};
use semio_s_artifact_block_3d_editor_config::{block3d_window_view, Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_editor_modes::world::{default_vortex_kind, instance_offset_for_representation, resolve_brush_vortex_kind_id};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_block_3d_editor_modes::BLOCK3D_PLAY_APP_ID;

/// 🪪️ The tool verb every place transaction is stamped with: `block3d-play#worldSurfacePlace`.
pub const PLACE_VORTEX_VERB: &str = "worldSurfacePlace";

/// 🎯️ Manifest action id `worldSurfacePlace`, wire key `placeVortex`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "placeVortex")]
pub struct PlaceVortex {
    pub window_id: String,
    pub object_id: String,
    pub position: [f64; 3],
    pub normal: [f64; 3],
}

pub fn handle(payload: &PlaceVortex, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let view = block3d_window_view(cfg.snapshot, &payload.window_id);
    let offset = instance_offset_for_representation(doc.snapshot, &view, &payload.object_id);
    let local_position = [payload.position[0] - offset[0], payload.position[1] - offset[1], payload.position[2] - offset[2]];
    let direction = if cfg.snapshot.brush_flip { [-payload.normal[0], -payload.normal[1], -payload.normal[2]] } else { payload.normal };
    let vortex_kind_id = resolve_brush_vortex_kind_id(doc.snapshot, cfg.snapshot);
    let mut operations = Vec::new();
    if semio_s_artifact_block_3d_model::vortex_kinds_of(doc.snapshot).is_empty() {
        operations.push(semio_s_artifact_block_3d_mut_vortex_kinds::create_vortex_kind::create_vortex_kind(default_vortex_kind()));
    }
    let id = semio_s_artifact_block_3d_schema::next_id(doc.snapshot.vortices.iter().map(|vortex| vortex.id.as_str()), "vortex-");
    operations.push(semio_s_artifact_block_3d_mut_vortices::create_vortex::create_vortex(Block3dVortexTemplate { id, vortex_kind: vortex_kind_id, position: local_position, direction, radius: cfg.snapshot.brush_radius, label: None }));
    let authoring_seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
    Ok(Emit::tool_once(semio_s_artifact_block_3d_editor_modes::BLOCK3D_PLAY_APP_ID, PLACE_VORTEX_VERB, authoring_seed, operations))
}

}

pub mod set_brush_flip {
//! 🔄️ Block 3D play app command — `set-brush-flip`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setBrushFlip")]
pub struct SetBrushFlip {
    pub flip: bool,
}

pub fn handle(payload: &SetBrushFlip, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetBrushFlip { flip: payload.flip }]))
}

}

pub mod set_brush_radius {
//! 📏️ Block 3D play app command — `set-brush-radius`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setBrushRadius")]
pub struct SetBrushRadius {
    pub radius: f64,
}

pub fn handle(payload: &SetBrushRadius, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetBrushRadius { radius: payload.radius }]))
}

}

pub mod set_brush_vortex_kind {
//! 🧷️ Block 3D play app command — `set-brush-vortex-kind`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "setBrushVortexKind")]
pub struct SetBrushVortexKind {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub vortex_kind_id: Option<String>,
}

pub fn handle(payload: &SetBrushVortexKind, _doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    Ok(Emit::config(vec![Block3dConfigMutation::SetBrushVortexKind { vortex_kind_id: payload.vortex_kind_id.clone() }]))
}

}
