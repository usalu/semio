//! 🖼️ Owned, cancellable renderer raster decode work.
use std::sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, TryRecvError}};
use semio_framework_pixels::image_decoding::{decode_encoded_blocking, EncodedDecodeLimits};

/// 🖼️ Straight-alpha raster bytes and dimensions returned by a renderer decode worker.
pub type DecodedRaster = (Vec<u8>, u32, u32);

/// 🧵️ Owns one worker result and cancels work when dropped.
pub struct RasterDecodeHandle {
    cancelled: Arc<AtomicBool>,
    result: Receiver<Option<DecodedRaster>>,
}

impl RasterDecodeHandle {
    /// 📥️ Moves encoded bytes to the worker, returning the same donor if admission fails.
    pub fn encoded(bytes: Vec<u8>, limits: EncodedDecodeLimits) -> Result<Self, Vec<u8>> {
        Self::encoded_with(bytes, limits, |work| Self::spawn(work))
    }

    fn encoded_with(bytes: Vec<u8>, limits: EncodedDecodeLimits, submit: impl FnOnce(Box<dyn FnOnce(&AtomicBool) -> Option<DecodedRaster> + Send>) -> Option<Self>) -> Result<Self, Vec<u8>> {
        let donor = Arc::new(std::sync::Mutex::new(Some(bytes)));
        let worker_donor = donor.clone();
        match submit(Box::new(move |cancelled| {
            let bytes = worker_donor.lock().unwrap_or_else(|error| error.into_inner()).take()?;
            let image = decode_encoded_blocking(bytes, limits, &|| cancelled.load(Ordering::Acquire)).ok()?.upright();
            Some((image.pixels, image.width, image.height))
        })) {
            Some(handle) => Ok(handle),
            None => {
                let bytes = donor.lock().unwrap_or_else(|error| error.into_inner()).take().expect("rejected worker retains donor");
                Err(bytes)
            },
        }
    }

    /// 🧵️ Runs owned source conversion and decoding on the renderer worker.
    pub fn spawn(work: impl FnOnce(&AtomicBool) -> Option<DecodedRaster> + Send + 'static) -> Option<Self> {
        let (send, result) = mpsc::sync_channel(1);
        let cancelled = Arc::new(AtomicBool::new(false));
        let flag = cancelled.clone();
        let job = move || {
            let output = work(&flag);
            if !flag.load(Ordering::Acquire) {
                let _ = send.try_send(output);
                wake_raster_frame();
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        semio_renderer_wgpu_host_base::renderer_worker_pool().try_submit(semio_framework_async::Lane::Maintenance, Box::new(job)).ok()?;
        #[cfg(target_arch = "wasm32")]
        job();
        Some(Self { cancelled, result })
    }

    /// 📬️ Receives the result without blocking the frame.
    pub fn try_recv(&self) -> Result<Option<DecodedRaster>, TryRecvError> { self.result.try_recv() }
}

impl Drop for RasterDecodeHandle {
    fn drop(&mut self) { self.cancelled.store(true, Ordering::Release); }
}

/// 🔔️ Requests another frame after raster work advances.
pub fn wake_raster_frame() {
    #[cfg(not(target_arch = "wasm32"))]
    semio_renderer_wgpu_host_base::request_retained_image_raster_frame();
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn refused_worker_returns_exact_donor() {
        let mut bytes = Vec::with_capacity(64);
        bytes.extend_from_slice(b"encoded image");
        let pointer = bytes.as_ptr();
        let capacity = bytes.capacity();
        let returned = match RasterDecodeHandle::encoded_with(bytes, EncodedDecodeLimits::MAXIMUM, |_| None) {
            Ok(_) => panic!("worker unexpectedly admitted"),
            Err(bytes) => bytes,
        };
        assert_eq!(returned, b"encoded image");
        assert_eq!(returned.as_ptr(), pointer);
        assert_eq!(returned.capacity(), capacity);
    }

    #[test]
    fn encoded_original_applies_exif_orientation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🖼️canvas2d-exif.json")).unwrap();
        let bytes = semio_framework_io_base64::base64_standard_decode(fixture["base64"].as_str().unwrap()).unwrap();
        let pixels = fixture["pixels"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let expected = (pixels, fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
        let worker = RasterDecodeHandle::encoded(bytes, EncodedDecodeLimits::MAXIMUM).expect("worker admitted");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            match worker.try_recv() {
                Ok(Some(decoded)) => { assert_eq!(decoded, expected); break; }
                Ok(None) | Err(TryRecvError::Disconnected) => panic!("raster decoding failed"),
                Err(TryRecvError::Empty) if std::time::Instant::now() < deadline => std::thread::yield_now(),
                Err(TryRecvError::Empty) => panic!("raster worker timed out"),
            }
        }
    }

    #[test]
    fn owned_png_matches_reference() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-raster-order/🔣️.json")).unwrap();
        let source = fixture["layers"][1]["dataUrl"].as_str().unwrap().strip_prefix("data:image/png;base64,").unwrap();
        let bytes = semio_framework_io_base64::base64_standard_decode(source).unwrap();
        let reference = image::load_from_memory(&bytes).unwrap().to_rgba8();
        let expected = (reference.as_raw().clone(), reference.width(), reference.height());
        let worker = RasterDecodeHandle::encoded(bytes, EncodedDecodeLimits::MAXIMUM).expect("worker admitted");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            match worker.try_recv() {
                Ok(Some(decoded)) => { assert_eq!(decoded, expected); break; }
                Ok(None) | Err(TryRecvError::Disconnected) => panic!("raster decoding failed"),
                Err(TryRecvError::Empty) if std::time::Instant::now() < deadline => std::thread::yield_now(),
                Err(TryRecvError::Empty) => panic!("raster worker timed out"),
            }
        }
    }
}
