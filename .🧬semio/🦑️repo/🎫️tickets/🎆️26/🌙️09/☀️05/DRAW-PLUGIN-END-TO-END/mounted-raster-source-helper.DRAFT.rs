//! 🖼️ Bridges a mounted scene turn to an authenticated raster lookup.
use semio_framework_job::{OriginalWorkFailure,StepContext};
use semio_s_artifact_draw_drawing_scene::{identity::SceneIdentity,preparation::{DocumentSceneError,DocumentVectorJob,DocumentVectorProgress,SnapshotRasterLookup}};

/// 🛂️ Refuses stale mounted authority before borrowing published raster custody.
fn advance_mounted_rasters<L:SnapshotRasterLookup>(
 producer:&mut DocumentVectorJob<'_>,identity:SceneIdentity,lookup:&L,cx:&mut StepContext<'_>,
)->Option<Result<DocumentVectorProgress,OriginalWorkFailure<DocumentSceneError>>>{
 if !producer.snapshot_authority_matches(identity.generation,identity.revision){return None}
 Some(producer.advance_original_with_rasters(lookup,cx))
}
