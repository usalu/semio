//! 🖼️ Bounded validation of encoded thumbnails before durable publication.

pub use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::thumbnail_staging::{HashedThumbnail, ThumbnailLeafLoan, PngDecodeError, PngDecodeProgress, ThumbnailOwnedLeaf, ThumbnailPixelAdmission, ThumbnailPixelJob, VerifiedThumbnailInfo, ThumbnailPngEnvelope, ThumbnailStaging, ThumbnailStagingError, ThumbnailStagingInput};

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{ByteBuffer, RemodelingContentDigest, RemodelingContentKind, ThumbnailBinding, ThumbnailBlob, THUMBNAIL_BYTES_MAX, THUMBNAIL_RECIPE};
use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io as jpg;

pub(super) fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.get(8..16) != Some(&b"\0\0\0\rIHDR"[..]) { return None; }
    Some((u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?), u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?)))
}

/// ✅️ Verifies exact bytes, dimensions, format and successful decoding without reading the original image.
pub fn verify_thumbnail_encoded(blob: &ThumbnailBlob, bytes: &[u8]) -> bool {
    if !blob.within_limits() || bytes.len() != blob.byte_length as usize { return false; }
    let mut digest = RemodelingContentDigest::default();
    digest.record(bytes);
    if digest.content_id(RemodelingContentKind::Image) != blob.content_id { return false; }
    verify_thumbnail_image(blob, bytes)
}

pub(super) fn verify_thumbnail_image(blob: &ThumbnailBlob, bytes: &[u8]) -> bool {
    match blob.mime.as_str() {
        "image/png" => {
            if png_size(bytes) != Some((blob.width, blob.height)) { return false; }
            semio_framework_pixels::decode_png(bytes).is_ok_and(|image| image.width == blob.width && image.height == blob.height)
        }
        "image/jpeg" => {
            if jpg::jpg_frame_size(&bytes).ok() != Some((blob.width, blob.height)) { return false; }
            let Ok(mut decoder) = jpg::JpgStepDecoder::with_pixel_limit(&bytes, 65_536) else { return false };
            for _ in 0..1024 {
                match decoder.step(&bytes, 4096) {
                    Ok(Some(image)) => return image.image.width == blob.width && image.image.height == blob.height,
                    Ok(None) => {},
                    Err(_) => return false,
                }
            }
            false
        }
        _ => false,
    }
}

/// 🧱️ Encoded leaves and their source-bound descriptor, ready for a guarded transaction.
pub struct PreparedThumbnailContent {
    pub binding: ThumbnailBinding,
    pub chunks: Vec<ByteBuffer>,
}

/// ⚠️ Why a produced thumbnail could not be admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbnailAdmissionError { InvalidMetadata, InvalidEncoding, AlreadyFinished }

/// ⏱️ One bounded admission step.
pub enum ThumbnailAdmissionProgress { Working, Complete(PreparedThumbnailContent), Failed(ThumbnailAdmissionError) }

#[derive(Clone, Copy, PartialEq, Eq)]
enum AdmissionPhase { Hash, Headers, Initialize, Decode, Leaves, Finished }

/// 🧱️ Owned, cancellable admission of a canonical producer PNG; dropping it cancels the work.
pub struct ThumbnailAdmission {
    bytes: Vec<u8>,
    binding: Option<ThumbnailBinding>,
    digest: RemodelingContentDigest,
    offset: usize,
    cursor: usize,
    idats: usize,
    rows: u32,
    decoder: Option<semio_framework_pixels::PngScanlineDecoder>,
    chunks: Vec<ByteBuffer>,
    phase: AdmissionPhase,
}

impl ThumbnailAdmission {
    /// 📥️ Starts admission without decoding or reading the original image.
    pub fn new(source_content_id: &str, recipe: &str, mime: &str, width: u32, height: u32, bytes: Vec<u8>) -> Result<Self, ThumbnailAdmissionError> {
        if recipe != THUMBNAIL_RECIPE || mime != "image/png" || bytes.is_empty() || bytes.len() > THUMBNAIL_BYTES_MAX { return Err(ThumbnailAdmissionError::InvalidMetadata); }
        let blob = ThumbnailBlob { content_id: "pending".into(), mime: mime.into(), width, height, byte_length: bytes.len() as u32, leaf_count: bytes.len().div_ceil(4096) as u32 };
        let binding = ThumbnailBinding { source_content_id: source_content_id.into(), recipe: recipe.into(), blob: Some(blob), failure: None };
        if !binding.within_limits() || png_size(&bytes) != Some((width, height)) || bytes.get(24..29) != Some(&[8, 6, 0, 0, 0][..]) { return Err(ThumbnailAdmissionError::InvalidMetadata); }
        Ok(Self { bytes, binding: Some(binding), digest: RemodelingContentDigest::default(), offset: 0, cursor: 8, idats: 0, rows: 0, decoder: None, chunks: Vec::new(), phase: AdmissionPhase::Hash })
    }

    /// 📊️ Encoded bytes hashed and their total.
    pub fn hashed_bytes(&self) -> (usize, usize) { (if self.phase == AdmissionPhase::Hash { self.offset } else { self.bytes.len() }, self.bytes.len()) }

    fn fail(&mut self, error: ThumbnailAdmissionError) -> ThumbnailAdmissionProgress {
        self.phase = AdmissionPhase::Finished;
        ThumbnailAdmissionProgress::Failed(error)
    }

    /// ⏭️ Advances hashing or decoding by at most 4096 units, four chunk headers, or one durable leaf.
    pub fn advance(&mut self, budget: usize) -> ThumbnailAdmissionProgress {
        if self.phase == AdmissionPhase::Finished { return ThumbnailAdmissionProgress::Failed(ThumbnailAdmissionError::AlreadyFinished); }
        if budget == 0 { return ThumbnailAdmissionProgress::Working; }
        match self.phase {
            AdmissionPhase::Hash => {
                let end = self.offset.saturating_add(budget.min(4096)).min(self.bytes.len());
                self.digest.record(&self.bytes[self.offset..end]); self.offset = end;
                if end == self.bytes.len() {
                    if let Some(blob) = self.binding.as_mut().and_then(|binding| binding.blob.as_mut()) { blob.content_id = self.digest.content_id(RemodelingContentKind::Image); } else { return self.fail(ThumbnailAdmissionError::InvalidMetadata); }
                    self.offset = 0; self.phase = AdmissionPhase::Headers;
                }
            }
            AdmissionPhase::Headers => {
                for _ in 0..budget.min(4) {
                    let Some(header) = self.bytes.get(self.cursor..self.cursor.saturating_add(8)) else { return self.fail(ThumbnailAdmissionError::InvalidEncoding) };
                    let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
                    let kind = [header[4], header[5], header[6], header[7]];
                    let Some(end) = self.cursor.checked_add(12).and_then(|start| start.checked_add(length)).filter(|end| *end <= self.bytes.len()) else { return self.fail(ThumbnailAdmissionError::InvalidEncoding) };
                    if self.cursor == 8 {
                        if kind != *b"IHDR" || length != 13 { return self.fail(ThumbnailAdmissionError::InvalidEncoding); }
                    } else if kind == *b"IDAT" {
                        self.idats += 1;
                        let Some(blob) = self.binding.as_ref().and_then(|binding| binding.blob.as_ref()) else { return self.fail(ThumbnailAdmissionError::InvalidMetadata) };
                        let expected = ((blob.width as usize * 4 + 1) * blob.height as usize).div_ceil(4096);
                        if self.idats > expected { return self.fail(ThumbnailAdmissionError::InvalidEncoding); }
                    } else if kind == *b"IEND" {
                        let Some(blob) = self.binding.as_ref().and_then(|binding| binding.blob.as_ref()) else { return self.fail(ThumbnailAdmissionError::InvalidMetadata) };
                        let expected = ((blob.width as usize * 4 + 1) * blob.height as usize).div_ceil(4096);
                        if length != 0 || self.idats != expected || end != self.bytes.len() { return self.fail(ThumbnailAdmissionError::InvalidEncoding); }
                        self.phase = AdmissionPhase::Initialize;
                    } else { return self.fail(ThumbnailAdmissionError::InvalidEncoding); }
                    self.cursor = end;
                    if self.phase == AdmissionPhase::Initialize { break; }
                }
            }
            AdmissionPhase::Initialize => {
                match semio_framework_pixels::PngScanlineDecoder::new(&self.bytes) {
                    Ok(decoder) => { self.decoder = Some(decoder); self.phase = AdmissionPhase::Decode; },
                    Err(_) => return self.fail(ThumbnailAdmissionError::InvalidEncoding),
                }
            }
            AdmissionPhase::Decode => {
                let Some(decoder) = self.decoder.as_mut() else { return self.fail(ThumbnailAdmissionError::InvalidEncoding) };
                match decoder.step(budget.min(4096)) {
                    Ok(semio_framework_pixels::PngScanlineStep::Pending) => {},
                    Ok(semio_framework_pixels::PngScanlineStep::Row(row)) => {
                        let Some(blob) = self.binding.as_ref().and_then(|binding| binding.blob.as_ref()) else { return self.fail(ThumbnailAdmissionError::InvalidMetadata) };
                        if row.len() != blob.width as usize * 4 || self.rows >= blob.height { return self.fail(ThumbnailAdmissionError::InvalidEncoding); }
                        self.rows += 1;
                    }
                    Ok(semio_framework_pixels::PngScanlineStep::Done) => {
                        let Some(blob) = self.binding.as_ref().and_then(|binding| binding.blob.as_ref()) else { return self.fail(ThumbnailAdmissionError::InvalidMetadata) };
                        if self.rows != blob.height { return self.fail(ThumbnailAdmissionError::InvalidEncoding); }
                        self.decoder = None; self.offset = 0; self.phase = AdmissionPhase::Leaves;
                    }
                    Err(_) => return self.fail(ThumbnailAdmissionError::InvalidEncoding),
                }
            }
            AdmissionPhase::Leaves => {
                if self.offset < self.bytes.len() {
                    let end = self.offset.saturating_add(4096).min(self.bytes.len());
                    self.chunks.push(ByteBuffer::from_u8_slice(&self.bytes[self.offset..end])); self.offset = end;
                } else {
                    let Some(binding) = self.binding.take() else { return self.fail(ThumbnailAdmissionError::InvalidMetadata) };
                    self.phase = AdmissionPhase::Finished;
                    return ThumbnailAdmissionProgress::Complete(PreparedThumbnailContent { binding, chunks: std::mem::take(&mut self.chunks) });
                }
            }
            AdmissionPhase::Finished => return ThumbnailAdmissionProgress::Failed(ThumbnailAdmissionError::AlreadyFinished),
        }
        ThumbnailAdmissionProgress::Working
    }
}


