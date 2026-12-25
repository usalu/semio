//! 📤️ process3d -> step: the exact B-Rep of the replayed stock in metres.

use semio_framework_3d_brep_engine_solid_exchange::SolidExporter;
use semio_s_artifact_process_process3d_model::snapshot::ProcessWorkingScene;
use semio_s_artifact_stdio_step::geometry::StepMetresSolidExporter;

/// 📤️ The STEP file of the stock at the cursor; `None` when no solid remains.
pub fn serialize_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    let mut session = semio_s_artifact_process_process3d_inferences::ProcessKernelReplay::new();
    let Some(handle) = semio_s_artifact_process_process3d_inferences::replay_process(&mut session, scene, resolved_up_to).map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    semio_framework_async::poll::resolve_ready(StepMetresSolidExporter.export(session.kernel(), &[handle], crate::exchange::PROCESS3D_TESSELLATION_TOLERANCE)).map(Some).map_err(|error| error.to_string())
}
