/// 🏗️ Prepares one raster under ledger credit without publishing to the surface queue.
pub fn prepare_canvas_raster_private(key: String, data_url: &str) -> Result<(semio_ui_prepared::PreparedRasterProducer, String), semio_ui_prepared::PreparedRasterRejected> {
    let reservation = PreparedRasterReservation::try_reserve_source(key, data_url.len())?;
    let bytes = match decode_canvas_image_source(data_url) {
        Some(bytes) => bytes,
        None => return Err(reservation.reject("raster source dimensions failed", Vec::new()).into_content_refusal()),
    };
    let (width, height) = match semio_framework_intrinsic_size::raster_dimensions(&bytes) {
        Ok(size) => size,
        Err(_) => return Err(reservation.reject_with_retained("raster source dimensions failed", Vec::new(), bytes).into_content_refusal()),
    };
    let (reservation, bytes) = reservation.claim_with_retained(width, height, bytes)?;
    let Some((pixels, decoded_width, decoded_height)) = decode_canvas_image_bytes(&bytes) else {
        return Err(reservation.reject_with_retained("raster source decode failed", Vec::new(), bytes).into_content_refusal());
    };
    let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
    if decoded_width != width || decoded_height != height || expected > RASTER_UPLOAD_BYTE_CAPACITY || pixels.len() != expected {
        return Err(reservation.reject_with_retained("decoded raster exceeded Canvas upload credits", pixels, bytes).into_content_refusal());
    }
    reservation.finalize(pixels, bytes, width, height)
}
