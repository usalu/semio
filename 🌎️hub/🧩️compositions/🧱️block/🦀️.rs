//! 🧱️ Block composition of independently owned 2D, 3D and 5D artifact packages.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, NeedsLabel, Plugin, PluginApp, PluginBuilder};

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the block editor and viewer surfaces.
    pub enum BlockApps: PluginApp {
        Block2dEditor(VcsArtifactApp<EditorApp<semio_s_artifact_block_2d_editor::Block2dPlayApp>>),
        Block2dViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_block_2d_viewer::Block2dViewer>>),
        Block3dEditor(semio_s_artifact_block_3d::Block3dEditorApp),
        Block3dViewer(semio_s_artifact_block_3d::Block3dViewerApp),
        Block5dEditor(VcsArtifactApp<EditorApp<semio_s_artifact_block_5d_editor::Block5dPlayApp>>),
        Block5dViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_block_5d_viewer::Block5dViewer>>),
    }
}
//#endregion 🗃️Apps

//#region 🔌️Registration
/// 🔌️ Composes the three artifact declarations with their mutation rosters and activation events.
pub fn plugin() -> Result<Plugin<BlockApps>, PluginAssemblyError> {
    let builder = PluginBuilder::<NeedsLabel, BlockApps>::new("block")
        .label(semio_plugin::LocalizedLabel::native("Block", "Block"))
        .version("0.1.0")
        .package_id("semio:block")
        .picker_custody_receipt("s.block.block3d@1/*#editor", "block3d-world", "openImportBrep")
        .picker_custody_receipt("s.block.block5d@1/*#editor", "block5d-board", "openImportBrep")
        .picker_custody_receipt("s.block.block5d@1/*#editor", "block5d-world", "openImportBrep")
        .tags(["3d-artifacts"])
        .declare_artifact(semio_s_artifact_block_2d::artifact::<BlockApps>())
        .declare_artifact(semio_s_artifact_block_3d::artifact::<BlockApps>())
        .declare_artifact(semio_s_artifact_block_5d::artifact::<BlockApps>())
        .editor_mutation_roster::<semio_s_artifact_block_2d_editor::Block2dPlayApp>()
        .viewer_mutation_roster::<semio_s_artifact_block_2d_viewer::Block2dViewer>()
        .editor_mutation_roster::<semio_s_artifact_block_3d_editor::Block3dPlayApp>()
        .viewer_mutation_roster::<semio_s_artifact_block_3d_viewer::Block3dViewer>()
        .editor_mutation_roster::<semio_s_artifact_block_5d_editor::Block5dPlayApp>()
        .viewer_mutation_roster::<semio_s_artifact_block_5d_viewer::Block5dViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_block_2d_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_block_3d_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_block_5d_model::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist block2d/block3d/block5d edits to the open document".into(), optional: false });
    semio_s_plugin_puzzle_assembly::delivery::mesh_asset_declarations().into_iter().fold(builder, |builder, asset| builder.asset(asset)).try_build()
}
//#endregion 🔌️Registration

//#region 🧪️SurfaceTests
/// 🧪️ Verifies read-only viewers and matching editor/viewer dialects.
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🧪️SurfaceTests

