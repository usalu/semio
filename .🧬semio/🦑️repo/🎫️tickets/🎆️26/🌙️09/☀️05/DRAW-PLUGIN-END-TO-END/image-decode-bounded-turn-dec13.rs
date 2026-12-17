/// 🧾 Keeps the actual retained receipt and work when one image decode action fails.
#[derive(Debug)]
pub struct ImageDecodeTurn {
    pub result: Result<ImageDecodeProgress, ImageDecodeError>,
    pub progress: RetainedCloneProgress,
    pub work: u128,
    pub reconciled: bool,
}

impl ImageDecodeJob {
    /// ⏱️ Quotes one source or PNG action without activating the unaccounted JPEG route.
    pub fn next_canvas_work_demand(&self) -> Result<u64, ImageDecodeError> {
        self.check()?;
        match self.phase {
            "complete" | "transferred" => Ok(0),
            "jpeg" => Err(ImageDecodeError::Invalid("JPEG work is not accounted")),
            "png" => self.png.as_ref().ok_or(ImageDecodeError::Invalid("PNG decoder is absent"))?.next_nonpaged_work_demand().map_err(|_| ImageDecodeError::Invalid("PNG work demand refused")),
            _ if self.jpeg_source => Err(ImageDecodeError::Invalid("JPEG work is not accounted")),
            _ => Ok(1),
        }
    }

    /// 🪜 Advances at most one admitted child transition and retains its failure receipt.
    pub fn advance_one(&mut self, source: &str, effect: &mut RetainedAllocationEffect<'_>) -> ImageDecodeTurn {
        let empty = |result| ImageDecodeTurn { result, progress: Default::default(), work: 0, reconciled: true };
        if let Err(error) = self.check() { return empty(Err(error)) }
        if source.as_ptr() as usize != self.source_identity || source.len() != self.source_length { return empty(Err(ImageDecodeError::Invalid("Original encoded image source changed"))) }
        let grant = effect.grant();
        if grant.maximum_items == 0 || self.phase == "complete" { return empty(Ok(self.progress())) }
        let copy = match self.next_copy_byte_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) };
        let capacity = match self.next_capacity_byte_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) };
        let depth = match self.next_depth_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) };
        if copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes || depth > grant.maximum_depth { return empty(Ok(self.progress())) }
        let remaining = match effect.remaining_work_units() { Ok(value) => value, Err(_) => return empty(Err(ImageDecodeError::WorkLimit)) };
        let work = if self.jpeg_source { 1 } else { match self.next_canvas_work_demand() { Ok(value) => value, Err(error) => return empty(Err(error)) } };
        if remaining < work { return empty(Ok(self.progress())) }
        let phase = self.phase;
        let child = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth };
        let before = effect.performed_work();
        let marker_before = *effect.actual();
        let result = self.step(source, child, effect);
        let work = effect.performed_work().saturating_sub(before);
        self.work = self.work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));
        let marker_after = *effect.actual();
        let physical_matches = |progress: RetainedCloneProgress| progress.fits(grant) && if marker_before == marker_after { progress.retained_capacity_bytes == 0 } else { marker_before.is_none() && marker_after == Some(progress.retained_capacity_bytes) };
        match result {
            Ok(progress) => ImageDecodeTurn { result: Ok(self.progress()), progress, work, reconciled: physical_matches(progress) },
            Err(error) => {
                self.failed = Some(error.clone());
                let (progress, reconciled) = match phase {
                    "header" | "validate" | "decode" => (self.source.last_turn_progress(), true),
                    "png" if !matches!(&error, ImageDecodeError::WorkLimit) => self.png.as_ref().map_or((Default::default(), false), |child| (child.last_turn_progress(), true)),
                    _ => (Default::default(), false),
                };
                ImageDecodeTurn { result: Err(error), progress, work, reconciled: reconciled && physical_matches(progress) }
            }
        }
    }
}
