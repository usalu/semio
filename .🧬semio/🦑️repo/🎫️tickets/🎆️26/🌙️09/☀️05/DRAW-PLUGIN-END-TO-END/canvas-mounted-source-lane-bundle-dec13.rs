    /// 📦 Moves all acquired lanes and their claim together after the candidate slot is revalidated.
    pub fn take_bundle_original(
        &mut self,
        slot: &SceneSlot<'_>,
        window_generation: u64,
        candidate_document_generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(CanvasMountedSourceBundle, RetainedCloneProgress)>, ValueError> {
        let Some(claim) = self.ready_claim() else { return Ok(None); };
        if !self.matches_original(slot, window_generation, candidate_document_generation) {
            return Err(ValueError::invariant("mounted Canvas source changed before takeover"));
        }
        if self.outputs.iter().map(|lane| lane.as_ref().map(String::len)).ne(self.lengths) {
            return Ok(None);
        }
        let bytes = size_of::<[Option<String>; 3]>() + size_of::<CanvasMountedSourceBundle>();
        if !pay(effect, bytes, 1)? {
            return Ok(None);
        }
        let [base, overlay, raster] = std::mem::take(&mut *self.outputs);
        Ok(Some((CanvasMountedSourceBundle { claim, base, overlay, raster }, receipt(bytes))))
    }

