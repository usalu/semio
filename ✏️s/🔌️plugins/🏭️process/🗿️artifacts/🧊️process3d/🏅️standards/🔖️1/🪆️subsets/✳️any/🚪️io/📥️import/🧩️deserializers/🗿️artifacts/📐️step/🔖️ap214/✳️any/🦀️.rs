//! 📥️ process3d <- step: one exact closed solid, scaled to metres, becomes the stock.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_engine_solid_exchange::SolidImporter;
use semio_s_artifact_stdio_step::geometry::StepSolidImporter;

/// 📥️ The stock of a STEP file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let source = std::str::from_utf8(bytes).map_err(|error| invalid(error.to_string()))?;
    let scale = semio_s_artifact_stdio_step::step_length_in_metres(source).ok().flatten().ok_or(Process3dImportError::UnsupportedStepUnits)?;
    let mut kernel = Brep::new();
    let handles = semio_framework_async::poll::resolve_ready(StepSolidImporter.import(&mut kernel, bytes, crate::exchange::PROCESS3D_TESSELLATION_TOLERANCE)).map_err(|error| invalid(error.to_string()))?;
    let mut solids = handles.into_iter().filter(|handle| kernel.geometry_solid(handle).is_ok());
    let handle = solids.next().ok_or(Process3dImportError::MissingSolid)?;
    if solids.next().is_some() {
        return Err(Process3dImportError::MultipleSolids);
    }
    let handle = if scale == 1.0 { handle } else { kernel.scale_sync(&handle, scale, [0.0; 3]).map_err(|error| invalid(error.to_string()))? };
    let losses = source.contains("STYLED_ITEM").then(|| Process3dLoss::new("process3d.media.loss.presentation", Vec::new())).into_iter().collect();
    Ok(Process3dStock { solid: crate::exchange::captured_solid(&kernel, &handle)?, losses })
}
