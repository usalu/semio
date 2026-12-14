//! 🧩️ Cancellable native decode and bounded upload of authenticated canvas originals.
use crate::raster_decode_worker::{RasterDecodeHandle, wake_raster_frame};
use crate::{RasterTileBatch, RasterTileLayout, RasterTileUploadError, RasterUploadRefusal, CanvasOriginalTileKeys, queue_decoded_raster_upload_with_attempt};
use semio_framework_pixels::image_decoding::EncodedDecodeLimits;
use std::sync::mpsc::TryRecvError;
use semio_ui_prepared_staging::{RasterUploadDisposition, RasterUploadReceipt};
pub use semio_ui_draw_contract::RASTER_TEXTURE_TABLE_CAPACITY;

fn retry_raster_frame() {
    #[cfg(not(target_arch = "wasm32"))]
    semio_renderer_wgpu_host_base::request_retained_image_raster_retry();
}

/// 💾️ Maximum owned encoded bytes and decoded pixels for one mounted native original.
pub const NATIVE_CANVAS_ORIGINAL_LIMITS: EncodedDecodeLimits = EncodedDecodeLimits::MAXIMUM;

/// 🖼️ Holds one exact source until its surface-scoped tile layout is ready.
pub struct NativeCanvasOriginalTiles {
    surface: String,
    keys: CanvasOriginalTileKeys,
    phase: Phase,
    upload_revision: u64,
}

enum Phase {
    Encoded(Vec<u8>),
    Decoding(RasterDecodeHandle),
    WaitingForTextureSlots(RasterTileBatch),
    Uploading { batch: RasterTileBatch, attempt: Option<RasterUploadReceipt> },
    Ready(RasterTileLayout),
    Failed,
}

impl NativeCanvasOriginalTiles {
    /// 📥️ Moves verified encoded bytes into the surface's decode and upload owner.
    pub fn new(surface: String, link: &str, hash: &str, bytes: Vec<u8>) -> Self {
        let keys = CanvasOriginalTileKeys::new(&surface, link, hash);
        Self { surface, keys, phase: Phase::Encoded(bytes), upload_revision: 0 }
    }

    pub fn pending(&self) -> bool {
        matches!(self.phase, Phase::Encoded(_) | Phase::Decoding(_) | Phase::WaitingForTextureSlots(_) | Phase::Uploading { .. })
    }

    /// 🔔️ Whether a renderer turn can advance the active raster without waiting for a receipt or slots.
    pub fn requires_turn(&self, available_tiles: impl FnOnce() -> usize) -> bool {
        match &self.phase {
            Phase::Encoded(_) | Phase::Decoding(_) | Phase::Uploading { attempt: None, .. } => true,
            Phase::Uploading { attempt: Some(attempt), .. } => attempt.disposition() != RasterUploadDisposition::Pending,
            Phase::WaitingForTextureSlots(batch) => batch.count() <= available_tiles(),
            Phase::Ready(_) | Phase::Failed => false,
        }
    }

    /// 🎞️ References each admitted prefix as it enters the same candidate frame's upload queue.
    pub fn presentation(&self) -> Option<(RasterTileLayout, usize)> {
        match &self.phase {
            Phase::Uploading { batch, .. } if batch.completed() > 0 => Some((batch.layout(), batch.completed())),
            Phase::Ready(layout) => Some((*layout, layout.count())),
            _ => None,
        }
    }

    /// 🚰️ Advances one admitted decode result or one padded upload.
    pub fn advance(&mut self, available_tiles: usize) {
        self.phase = match std::mem::replace(&mut self.phase, Phase::Failed) {
            Phase::Encoded(bytes) => match RasterDecodeHandle::encoded(bytes, NATIVE_CANVAS_ORIGINAL_LIMITS) {
                Ok(worker) => Phase::Decoding(worker),
                Err(bytes) => {
                    retry_raster_frame();
                    Phase::Encoded(bytes)
                }
            },
            Phase::Decoding(worker) => match worker.try_recv() {
                Ok(Some((pixels, width, height))) => match RasterTileBatch::new(width, height, pixels) {
                    Ok(batch) => Self::admit_tiles(batch, available_tiles),
                    Err(_) => Phase::Failed,
                },
                Err(TryRecvError::Empty) => Phase::Decoding(worker),
                Ok(None) | Err(TryRecvError::Disconnected) => Phase::Failed,
            },
            Phase::WaitingForTextureSlots(batch) => Self::admit_tiles(batch, available_tiles),
            Phase::Uploading { batch, attempt } => self.stage(batch, attempt),
            terminal => terminal,
        };
    }

    /// 🧮️ Counts the full key range held by a staging or presented original.
    pub fn reserved_tiles(&self) -> usize {
        match &self.phase {
            Phase::Uploading { batch, .. } => batch.count(),
            Phase::Ready(layout) => layout.count(),
            _ => 0,
        }
    }

    fn admit_tiles(batch: RasterTileBatch, available_tiles: usize) -> Phase {
        if batch.count() > RASTER_TEXTURE_TABLE_CAPACITY {
            return Phase::Failed;
        }
        if batch.count() > available_tiles {
            return Phase::WaitingForTextureSlots(batch);
        }
        wake_raster_frame();
        Phase::Uploading { batch, attempt: None }
    }

    pub fn upload_revision(&self) -> u64 { self.upload_revision }

    fn stage(&mut self, mut batch: RasterTileBatch, attempt: Option<RasterUploadReceipt>) -> Phase {
        if let Some(attempt) = attempt {
            match attempt.disposition() {
                RasterUploadDisposition::Pending => return Phase::Uploading { batch, attempt: Some(attempt) },
                RasterUploadDisposition::Presented if batch.completed() == batch.count() => return Phase::Ready(batch.layout()),
                RasterUploadDisposition::Retry => {
                    if !batch.retry_last() {
                        return Phase::Failed;
                    }
                    retry_raster_frame();
                    return Phase::Uploading { batch, attempt: None };
                }
                RasterUploadDisposition::Presented => {}
            }
        }
        let staged = batch.stage_next(|index, tile, pixels| {
            let key = self.keys.key(index);
            let mut receipt = None;
            queue_decoded_raster_upload_with_attempt(&self.surface, key, tile.padded_width, tile.padded_height, pixels, || {
                let (observer, attempt) = RasterUploadReceipt::new(wake_raster_frame);
                receipt = Some(observer);
                Some(attempt)
            })?;
            receipt.ok_or(RasterUploadRefusal::Invalid("admitted raster lost its upload receipt"))
        });
        match staged {
            Ok(Some(attempt)) => {
                self.upload_revision = self.upload_revision.wrapping_add(1);
                Phase::Uploading { batch, attempt: Some(attempt) }
            }
            Ok(None) => Phase::Ready(batch.layout()),
            Err(RasterTileUploadError::Sink(RasterUploadRefusal::Busy)) => {
                retry_raster_frame();
                Phase::Uploading { batch, attempt: None }
            }
            Err(RasterTileUploadError::Backing | RasterTileUploadError::Sink(RasterUploadRefusal::Invalid(_))) => Phase::Failed,
        }
    }
}

impl Drop for NativeCanvasOriginalTiles {
    fn drop(&mut self) {
        if semio_renderer_wgpu_scene_state::cancel_queued_raster_uploads(&self.surface, |key| self.keys.owns(key)) {
            wake_raster_frame();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_renderer_wgpu_scene_state::{PendingRasterUploadCursor, PendingRasterUploadStep, RASTER_FIXTURE_GRANT, pending_raster_fixture_caller};

    #[test]
    fn abandoned_candidate_replays_same_tile_before_next_tile() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️raster-tiles.json")).unwrap();
        let size = &fixture["copy"]["size"];
        let width = size[0].as_u64().unwrap() as u32;
        let height = size[1].as_u64().unwrap() as u32;
        let pixels = (0..width).flat_map(|x| [x as u8, 0, 0, 255]).collect();
        let batch = RasterTileBatch::new(width, height, pixels).unwrap();
        let mut original = NativeCanvasOriginalTiles::new("canvas-retry".into(), "fixture-link", "fixture-hash", Vec::new());
        original.phase = Phase::WaitingForTextureSlots(batch);
        original.advance(1);
        assert!(original.pending(), "the two-tile original must wait for another key slot");
        assert!(original.presentation().is_none());
        assert_eq!(original.reserved_tiles(), 0);
        original.advance(2);
        assert_eq!(original.reserved_tiles(), 2);

        let mut caller = pending_raster_fixture_caller();
        let mut cursor = PendingRasterUploadCursor::default();
        for revision in 1..=2 {
            if revision == 2 {
                original.advance(RASTER_TEXTURE_TABLE_CAPACITY);
                assert!(original.presentation().is_none());
            }
            original.advance(RASTER_TEXTURE_TABLE_CAPACITY);
            assert_eq!(original.presentation().map(|(_, count)| count), Some(1));
            assert_eq!(original.upload_revision(), revision);
            original.advance(RASTER_TEXTURE_TABLE_CAPACITY);
            assert_eq!(original.upload_revision(), revision, "only one upload may be in flight");
            let checked = (0..4096).find_map(|_| {
                match caller.refreshed_turn(RASTER_FIXTURE_GRANT, |cx| cursor.step(cx)).unwrap() {
                    PendingRasterUploadStep::Pending => None,
                    PendingRasterUploadStep::Upload(checked) => Some(checked),
                    _ => panic!("expected the exact first tile"),
                }
            }).unwrap();
            let mut producer = checked.take().unwrap_or_else(|_| panic!("missing producer"));
            assert_eq!(producer.key(), original.keys.key(0));
            producer.begin_close();
            while !producer.terminal_is_empty() { producer.close_step(RASTER_FIXTURE_GRANT).unwrap(); }
        }
        caller.retire(RASTER_FIXTURE_GRANT);
    }
}
