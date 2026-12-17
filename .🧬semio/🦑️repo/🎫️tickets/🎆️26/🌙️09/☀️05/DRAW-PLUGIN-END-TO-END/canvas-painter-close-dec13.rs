//! ♻️ Partial, owned close for a private grouped Canvas painter.

/// ❌ A child close encountered ownership which cannot yet be quoted.
pub enum CanvasPainterCloseError { Capacity, Layer(semio_renderer_wgpu_scene_state::CanvasLayerRetirementBlocker) }

/// ⏳ One admitted Canvas painter close result.
pub enum CanvasPainterCloseStep { Pending, Complete }

/// 📦 Retains the original painter while its measured child slices retire.
pub struct CanvasPainterClose {
    painter: std::mem::ManuallyDrop<CanvasGroupPainter>,
    parts: std::mem::ManuallyDrop<crate::parts_retirement::CanvasPainterRetirementParts>,
    layer: Option<semio_renderer_wgpu_scene_state::CanvasLayerRetirement>,
    terminal: bool,
}

impl CanvasGroupPainter {
    /// 📏 Quotes the fixed ownership transfer needed to begin cancellation.
    pub fn close_begin_demand() -> semio_framework_job::RetainedCloneGrant {
        semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<CanvasPainterClose>() + std::mem::size_of::<CanvasGroupPainter>(), maximum_depth: 1, ..Default::default() }
    }

    /// 📥 Transfers the painter and first layer slices without freeing their allocations.
    pub fn begin_close(self, grant: semio_framework_job::RetainedCloneGrant) -> Result<(CanvasPainterClose, semio_framework_job::RetainedCloneProgress), Self> {
        let demand = Self::close_begin_demand();
        if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_depth < demand.maximum_depth { return Err(self); }
        let mut painter = std::mem::ManuallyDrop::new(self);
        let plan = crate::scope_retirement::CanvasScopePlanRetirement::new(std::mem::take(&mut painter.ops));
        let sources = crate::source_retirement::CanvasSourceListRetirement::new(std::mem::take(&mut painter.sources));
        let raster = crate::raster_retirement::CanvasRasterRequestsRetirement::new(painter.requests.take().unwrap_or_default());
        let (groups, path, text) = if let Some(layer) = painter.layers.last_mut() {
            (std::mem::take(&mut layer.groups), layer.segments.take().unwrap_or_default(), layer.text.take())
        } else { (Vec::new(), Vec::new(), None) };
        let groups = crate::group_retirement::CanvasGroupListRetirement::new(groups);
        let path = crate::field_retirement::CanvasVectorRetirement::new(path);
        let text = crate::field_retirement::CanvasTextRetirement::new(text);
        let parts = crate::parts_retirement::CanvasPainterRetirementParts::new(plan, groups, sources, raster, path, text);
        Ok((CanvasPainterClose { painter, parts: std::mem::ManuallyDrop::new(parts), layer: None, terminal: false }, semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, ..Default::default() }))
    }
}

impl CanvasPainterClose {
    /// 📏 Quotes the next close unit or describes the retained unsupported JSON.
    pub fn next_demand(&self) -> Result<semio_framework_job::RetainedCloneGrant, CanvasPainterCloseError> {
        use semio_framework_job::RetainedCloneGrant;
        if self.terminal { return Ok(RetainedCloneGrant::default()); }
        if !self.parts.is_empty() { return self.parts.next_demand().ok_or(CanvasPainterCloseError::Capacity); }
        if let Some(layer) = self.layer.as_ref() { return layer.next_demand().map_err(CanvasPainterCloseError::Layer); }
        if !self.painter.layers.is_empty() {
            let bytes = std::mem::size_of::<semio_renderer_wgpu_scene_state::CanvasLayer>().checked_add(std::mem::size_of::<semio_renderer_wgpu_scene_state::CanvasLayerRetirement>()).ok_or(CanvasPainterCloseError::Capacity)?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_depth: 1, ..Default::default() });
        }
        if self.painter.layers.capacity() != 0 {
            let bytes = self.painter.layers.capacity().checked_mul(std::mem::size_of::<semio_renderer_wgpu_scene_state::CanvasLayer>()).ok_or(CanvasPainterCloseError::Capacity)?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: bytes, maximum_depth: 1, ..Default::default() });
        }
        if !self.painter.stack.is_empty() { return Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() }); }
        if self.painter.stack.capacity() != 0 {
            let bytes = self.painter.stack.capacity().checked_mul(std::mem::size_of::<(usize, semio_ui_draw_contract::GroupMark)>()).ok_or(CanvasPainterCloseError::Capacity)?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: bytes, maximum_depth: 1, ..Default::default() });
        }
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Advances one admitted unit and keeps the remaining painter private.
    pub fn close_step(&mut self, grant: semio_framework_job::RetainedCloneGrant) -> Result<(CanvasPainterCloseStep, semio_framework_job::RetainedCloneProgress), CanvasPainterCloseError> {
        use semio_framework_job::RetainedCloneProgress;
        let demand = self.next_demand()?;
        if self.terminal { return Ok((CanvasPainterCloseStep::Complete, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_copy_bytes < demand.maximum_copy_bytes || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((CanvasPainterCloseStep::Pending, RetainedCloneProgress::default())); }
        if !self.parts.is_empty() { let (_, progress) = self.parts.close_step(grant).ok_or(CanvasPainterCloseError::Capacity)?; return Ok((CanvasPainterCloseStep::Pending, progress)); }
        if let Some(layer) = self.layer.as_mut() {
            let (done, progress) = layer.close_step(grant).map_err(CanvasPainterCloseError::Layer)?;
            if done { self.layer = None; }
            return Ok((CanvasPainterCloseStep::Pending, progress));
        }
        if let Some(layer) = self.painter.layers.pop() {
            self.layer = Some(semio_renderer_wgpu_scene_state::CanvasLayerRetirement::new(layer));
            return Ok((CanvasPainterCloseStep::Pending, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes, ..Default::default() }));
        }
        if self.painter.layers.capacity() != 0 { drop(std::mem::take(&mut self.painter.layers)); }
        else if self.painter.stack.pop().is_some() {}
        else if self.painter.stack.capacity() != 0 { drop(std::mem::take(&mut self.painter.stack)); }
        else {
            unsafe { std::mem::ManuallyDrop::drop(&mut self.parts); std::mem::ManuallyDrop::drop(&mut self.painter); }
            self.terminal = true;
            return Ok((CanvasPainterCloseStep::Complete, RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        Ok((CanvasPainterCloseStep::Pending, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }

    /// 🔎 Reports how many original layers remain under this owner.
    pub fn remaining_layers(&self) -> usize { if self.terminal { 0 } else { self.painter.layers.len() + usize::from(self.layer.is_some()) } }
}

impl Drop for CanvasPainterClose {
    fn drop(&mut self) {
        if !self.terminal && !std::thread::panicking() { panic!("Canvas painter close still owns its unretired remainder"); }
    }
}
