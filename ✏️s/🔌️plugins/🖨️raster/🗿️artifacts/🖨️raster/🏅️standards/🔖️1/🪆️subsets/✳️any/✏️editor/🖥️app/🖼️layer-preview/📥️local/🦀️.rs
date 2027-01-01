//! 📥️ A retained render-owned fallback for a current image without a matching published preview.
use super::*;
use semio_s_artifact_raster_raster_editor_thumbnail_work::RasterThumbnailVersion;
use semio_s_artifact_raster_raster_model::SemioImageSnapshot;
use std::fmt::Write;

impl LayersPreviewWork {
    pub(super) fn start_local(&mut self, doc: &ArtifactView<'_, RasterSnapshot>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let (Some(operation), Some(incarnation)) = (doc.committed_render_operation(), doc.committed_document_incarnation()) else { return self.finish_without_text(cx) };
        let demand = RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        self.local = true;
        self.local_generation = operation.generation.0;
        self.local_revision = operation.canonical_base_revision;
        self.local_incarnation = incarnation;
        self.phase = 6;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(false)
    }

    pub(super) fn local_demand(&self) -> RetirementDemand {
        let bytes = match self.phase {
            5 if self.valid && self.text.is_some() => 2 * std::mem::size_of::<Option<UiText>>(),
            8 => RasterThumbnailWork::demands().copy_bytes + std::mem::size_of::<Option<RasterThumbnailWork>>() + std::mem::size_of::<Option<RasterImagePayload>>(),
            10 => RasterThumbnailWork::publish_demands().copy_bytes + std::mem::size_of::<Option<RasterThumbnailReady>>(),
            11 => std::mem::size_of::<Option<IndexedWork>>(),
            13 if self.text.is_none() => std::mem::size_of::<Option<UiText>>(),
            _ => 64,
        };
        RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
    }

    fn local_node<'a>(&self, snapshot: &'a RasterSnapshot) -> Option<&'a RasterLayerNode> {
        let locator = &self.locator.0;
        let root = snapshot.layers.get(locator.root)?;
        RasterLayerBoundsAuthority::layer_at(root, &locator.path[..locator.depth])
    }

    pub(super) fn step_local(&mut self, doc: &ArtifactView<'_, RasterSnapshot>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if self.phase == 5 && !self.valid { return Ok(true); }
        let (Some(operation), Some(incarnation)) = (doc.committed_render_operation(), doc.committed_document_incarnation()) else { return self.finish_without_text(cx) };
        let identity_work = 33u64.saturating_add(self.locator.0.depth as u64);
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() <= identity_work { return Ok(false); }
        cx.consume_fuel(identity_work);
        if operation.generation.0 != self.local_generation || operation.canonical_base_revision != self.local_revision || incarnation != self.local_incarnation { return self.finish_without_text(cx); }
        if self.phase == 6 {
            let demand = self.local_demand();
            if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let node = self.local_node(doc.snapshot);
            let candidate = match node {
                Some(RasterLayerNode::Pixel { image_key: Some(key), .. }) if (1..=128).contains(&key.len()) && self.locator.0.frames[self.locator.0.depth].phase == 0 => Some(key),
                _ => None,
            };
            if let Some(key) = candidate {
                self.key_pointer = key.as_ptr() as usize;
                self.key_length = key.len();
                self.row_pointer = node.expect("candidate has its source node") as *const RasterLayerNode as usize;
                self.lower = 0;
                self.upper = doc.snapshot.assets.len();
                self.offset = 0;
                self.phase = 7;
                cx.consume_fuel(1);
            } else {
                if cx.fuel_remaining() <= self.locator.0.depth as u64 { return Ok(false); }
                cx.consume_fuel(self.locator.0.depth as u64);
                if self.locator.0.step_where(doc.snapshot, |_| false, cx).map_err(ValueError::invariant)? { self.phase = 5; }
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            return Ok(self.phase == 5);
        }
        let Some(node) = self.local_node(doc.snapshot) else { return self.finish_without_text(cx) };
        let RasterLayerNode::Pixel { image_key: Some(key), .. } = node else { return self.finish_without_text(cx) };
        if self.row_pointer != node as *const RasterLayerNode as usize || self.key_pointer != key.as_ptr() as usize || self.key_length != key.len() { return self.finish_without_text(cx); }
        if self.phase == 7 {
            let demand = self.local_demand();
            if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            if self.lower == self.upper {
                if cx.fuel_remaining() <= self.locator.0.depth as u64 { return Ok(false); }
                cx.consume_fuel(self.locator.0.depth as u64);
                self.locator.0.step_where(doc.snapshot, |_| false, cx).map_err(ValueError::invariant)?;
                self.offset = 0;
                self.phase = 6;
            } else {
                let middle = self.lower + (self.upper - self.lower) / 2;
                let (candidate, _) = doc.snapshot.assets.entry_at(middle).ok_or_else(|| ValueError::invariant("Raster local preview map index disappeared"))?;
                let target = key.as_bytes();
                let other = candidate.as_bytes();
                let ordering = if self.offset < target.len().min(other.len()) {
                    let result = target[self.offset].cmp(&other[self.offset]);
                    if result == std::cmp::Ordering::Equal { self.offset += 1; None } else { Some(result) }
                } else { Some(target.len().cmp(&other.len())) };
                if let Some(ordering) = ordering {
                    self.offset = 0;
                    match ordering {
                        std::cmp::Ordering::Less => self.upper = middle,
                        std::cmp::Ordering::Greater => self.lower = middle + 1,
                        std::cmp::Ordering::Equal => { self.found = middle; self.phase = 8; }
                    }
                }
                cx.consume_fuel(1);
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            return Ok(false);
        }
        let (_, asset) = doc.snapshot.assets.entry_at(self.found).ok_or_else(|| ValueError::invariant("Raster local preview asset disappeared"))?;
        let Some(image) = semio_s_artifact_raster_raster_model::raster_asset_image_ref(asset) else { return self.finish_without_text(cx) };
        let version = RasterThumbnailVersion { generation: self.local_generation, canonical_revision: self.local_revision };
        if self.phase == 8 {
            let demand = self.local_demand();
            if cx.fuel_remaining() < 2 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            if image.frames.is_empty() { return self.finish_without_text(cx); }
            let Some(alias) = asset.local_owner::<SemioImageSnapshot>() else { return self.finish_without_text(cx) };
            let payload = match RasterImagePayload::from_shared(alias, cx.retained_grant()).result {
                Ok((payload, _)) => payload,
                Err(_) => unreachable!("the admitted alias grant cannot be refused"),
            };
            let turn = RasterThumbnailWork::admit(payload, version, cx.retained_grant());
            match turn.result {
                Ok((scan, _)) => { self.local_scan = Some(scan); self.phase = 9; }
                Err(payload) => { self.local_unused = Some(payload); self.phase = 5; }
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(2);
            return Ok(self.phase == 5);
        }
        if self.phase == 9 {
            let scan = self.local_scan.as_mut().expect("local scan was admitted");
            if !scan.matches_source(version, image) { return self.finish_without_text(cx); }
            let mut demand = RasterThumbnailWork::advance_demands();
            demand.copy_bytes += 1;
            if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(4096);
            if budget == 0 { return Ok(false); }
            let spent = scan.advance(budget);
            if spent != 0 {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(spent as u64);
            }
            if scan.is_complete() { self.phase = 10; }
            return Ok(false);
        }
        if self.phase == 10 {
            let demand = self.local_demand();
            if !retained_clone_grant_admits(cx.retained_grant(), demand) || cx.fuel_remaining() == 0 { return Ok(false); }
            let turn = self.local_scan.as_mut().expect("local scan was admitted").take_if(version, image, cx.retained_grant());
            match turn.result {
                Ok(Some((ready, _))) => { self.local_ready = Some(ready); self.phase = 11; }
                Ok(None) => return self.finish_without_text(cx),
                Err(()) => return Ok(false),
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_work(turn.work);
            return Ok(false);
        }
        let Some(ready) = self.local_ready.as_ref() else { return self.finish_without_text(cx) };
        if ready.version() != version || !std::ptr::eq(ready.image(), image) { return self.finish_without_text(cx); }
        if self.phase == 11 {
            let demand = self.local_demand();
            if !retained_clone_grant_admits(cx.retained_grant(), demand) || cx.fuel_remaining() == 0 { return Ok(false); }
            self.local_encoder = Some(IndexedWork::default());
            self.phase = 12;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        let text_demand = self.local_demand();
        let encoder = self.local_encoder.as_mut().expect("local encoder was admitted");
        if self.phase == 12 {
            let demand = RetirementDemand { copy_bytes: 128, depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(cx.retained_grant(), demand) || cx.fuel_remaining() == 0 { return Ok(false); }
            let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(cx.retained_grant().maximum_copy_bytes / demand.copy_bytes).min(4096);
            let spent = encoder.advance(ready.cells(), budget);
            if spent == 0 && encoder.result().is_none() { return self.finish_without_text(cx); }
            if spent != 0 {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes * spent, ..Default::default() })?;
                cx.consume_fuel(spent as u64);
            }
            if encoder.result().is_some() { self.phase = 13; }
            return Ok(false);
        }
        if !encoder.matches_source(ready.cells()) { return self.finish_without_text(cx); }
        let Some(uri) = encoder.result() else { return self.finish_without_text(cx) };
        if self.phase == 13 {
            let demand = text_demand;
            if !retained_clone_grant_admits(cx.retained_grant(), demand) || cx.fuel_remaining() == 0 { return Ok(false); }
            if self.text.is_none() { self.text = Some(UiText::default()); }
            else {
                let text = self.text.as_mut().expect("local text was admitted");
                if text.len() < uri.len() {
                    let at = text.len();
                    text.write_str(&uri[at..at + 1]).expect("indexed ASCII URI fits");
                } else { self.phase = 5; self.valid = true; }
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(self.phase == 5);
        }
        Ok(self.phase == 5 && self.valid)
    }
}
