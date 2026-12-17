//! ♻️ Retire private Canvas raster requests without touching the global upload queue.

/// 📦 Owns a private collector until every request and its queue backing have retired.
pub struct CanvasRasterRequestsRetirement {
    owner: std::mem::ManuallyDrop<CanvasRasterRequests>,
}

impl CanvasRasterRequestsRetirement {
    /// 📥 Transfers the original collector without copying or publishing.
    pub fn new(owner: CanvasRasterRequests) -> Self { Self { owner: std::mem::ManuallyDrop::new(owner) } }

    /// 🏁 Includes the queue allocation in terminal ownership.
    pub fn is_empty(&self) -> bool { self.owner.requests.is_empty() && self.owner.requests.capacity() == 0 }

    /// 📏 Quotes the next single original request allocation or queue backing.
    pub fn next_demand(&self) -> Result<semio_framework_job::RetainedCloneGrant, CanvasRasterRequestError> {
        if self.is_empty() { return Ok(Default::default()); }
        let release = if let Some(request) = self.owner.requests.back() {
            [&request.surface_id, &request.layer_id, &request.source, &request.key].into_iter().find(|value| value.capacity() != 0).map_or(0, String::capacity)
        } else {
            self.owner.requests.capacity().checked_mul(std::mem::size_of::<CanvasRasterRequest>()).ok_or(CanvasRasterRequestError::Capacity)?
        };
        Ok(semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Releases one quoted allocation or one empty request after admission.
    pub fn close_step(&mut self, grant: semio_framework_job::RetainedCloneGrant) -> Result<(bool, semio_framework_job::RetainedCloneProgress), CanvasRasterRequestError> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Ok((true, Default::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((false, Default::default())); }
        if let Some(request) = self.owner.requests.back_mut() {
            let (field, counted) = if request.surface_id.capacity() != 0 { (&mut request.surface_id, true) }
                else if request.layer_id.capacity() != 0 { (&mut request.layer_id, true) }
                else if request.source.capacity() != 0 { (&mut request.source, true) }
                else if request.key.capacity() != 0 { (&mut request.key, false) }
                else { self.owner.requests.pop_back(); return Ok((false, semio_framework_job::RetainedCloneProgress { copied_items: 1, ..Default::default() })); };
            let length = field.len();
            drop(std::mem::take(field));
            if counted { self.owner.source_bytes -= length; }
        } else {
            drop(std::mem::take(&mut self.owner.requests));
        }
        Ok((self.is_empty(), semio_framework_job::RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasRasterRequestsRetirement {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { std::mem::ManuallyDrop::drop(&mut self.owner) } }
        else if !std::thread::panicking() { panic!("Canvas raster requests abandoned before retirement"); }
    }
}
