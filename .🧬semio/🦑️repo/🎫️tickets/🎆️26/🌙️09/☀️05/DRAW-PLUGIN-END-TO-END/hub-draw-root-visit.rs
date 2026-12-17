//! 🗺️ Visit compact raster roots borrowed from one typed Draw snapshot.
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot,raster_blob::{BlobReference,RasterError}};
/// 🪢️ Delivers checked references without acquiring the pixel owner.
pub fn visit_snapshot<E>(snapshot:&DrawingSnapshot, mut checkpoint:impl FnMut()->Result<(),E>, mut accept:impl FnMut(BlobReference)->Result<(),E>)->Result<(),VisitError<E>> {
    for (_, asset) in snapshot.assets.iter() {
        checkpoint().map_err(VisitError::Control)?;
        if let Some(reference)=asset.blob.as_ref() {
            if !asset.valid_storage(){return Err(VisitError::Raster(RasterError::InvalidReference))}
            let root=reference.checked().map_err(VisitError::Raster)?.blob;
            accept(root).map_err(VisitError::Control)?;
        }
    }
    checkpoint().map_err(VisitError::Control)
}
#[derive(Debug)]
pub enum VisitError<E>{Raster(RasterError),Control(E)}
