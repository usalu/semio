    fn available(&self, surface: &str, item: &str, source: &str) -> Result<usize, CanvasRasterRequestError> {
        if !source.starts_with("data:") || surface.len().saturating_add(item.len()).saturating_add(32) > RASTER_UPLOAD_KEY_BYTE_CAPACITY
            || source.len() > RASTER_UPLOAD_BYTE_CAPACITY.saturating_mul(2)
        {
            return Err(CanvasRasterRequestError::Invalid);
        }
        let bytes = surface.len().checked_add(item.len()).and_then(|bytes| bytes.checked_add(source.len()))
            .ok_or(CanvasRasterRequestError::Capacity)?;
        let total = self.source_bytes.checked_add(bytes).ok_or(CanvasRasterRequestError::Capacity)?;
        if self.requests.len() >= self.max_requests || total > self.max_source_bytes {
            return Err(CanvasRasterRequestError::Capacity);
        }
        Ok(total)
    }

    fn push_request(&mut self, surface: &str, item: &str, source: &str, key: String, asset_source: Option<usize>, total: usize) -> Result<(), CanvasRasterRequestError> {
        let request = CanvasRasterRequest {
            surface_id: own_canvas_raster_text(surface)?,
            layer_id: own_canvas_raster_text(item)?,
            source: own_canvas_raster_text(source)?,
            key,
            asset_source,
        };
        self.requests.try_reserve(1).map_err(|_| CanvasRasterRequestError::Capacity)?;
        self.requests.push_back(request);
        self.source_bytes = total;
        Ok(())
    }

    pub fn collect(&mut self, surface_id: &str, layer_id: &str, source: &str) -> Result<String, CanvasRasterRequestError> {
        let total = self.available(surface_id, layer_id, source)?;
        let mut key = String::new();
        key.try_reserve_exact("canvas-image:".len() + surface_id.len() + 1 + layer_id.len())
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
        key.push_str("canvas-image:");
        key.push_str(surface_id);
        key.push(':');
        key.push_str(layer_id);
        if self.requests.iter().any(|request| request.key == key) {
            return Err(CanvasRasterRequestError::DuplicateKey);
        }
        self.push_request(surface_id, layer_id, source, own_canvas_raster_text(&key)?, None, total)?;
        Ok(key)
    }

    /// 🖼️ Reuses one image request while the owning painter retains its immutable source directory.
    pub(super) fn collect_asset(&mut self, surface: &str, asset: &str, source: &str) -> Result<&str, CanvasRasterRequestError> {
        if asset.is_empty() {
            return Err(CanvasRasterRequestError::Invalid);
        }
        let identity = source.as_ptr() as usize;
        if let Some(index) = self.requests.iter().position(|request| request.asset_source.is_some()
            && request.surface_id == surface && request.layer_id == asset)
        {
            let request = &self.requests[index];
            if request.asset_source != Some(identity) || request.source.len() != source.len() {
                return Err(CanvasRasterRequestError::DuplicateKey);
            }
            return Ok(&request.key);
        }
        let total = self.available(surface, asset, source)?;
        let mut key = String::new();
        key.try_reserve_exact("canvas-asset:".len() + 5 + surface.len() + asset.len())
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
        use std::fmt::Write as _;
        write!(&mut key, "canvas-asset:{}:{surface}{asset}", surface.len())
            .map_err(|_| CanvasRasterRequestError::Capacity)?;
        self.push_request(surface, asset, source, key, Some(identity), total)?;
        Ok(&self.requests.back().expect("newly collected raster request").key)
    }

