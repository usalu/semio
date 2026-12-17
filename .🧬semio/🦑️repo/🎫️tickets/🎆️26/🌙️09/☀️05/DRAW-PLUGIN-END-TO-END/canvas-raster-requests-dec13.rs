/// 🧺 Owns bounded raster requests until the containing frame is committed.
#[derive(Default)]
pub struct CanvasRasterRequests {
    requests: std::collections::VecDeque<CanvasRasterRequest>,
    source_bytes: usize,
    max_requests: usize,
    max_source_bytes: usize,
}

struct CanvasRasterRequest {
    surface_id: String,
    layer_id: String,
    source: String,
    key: String,
}

/// 🚫 Refuses collection without changing the existing private requests.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasRasterRequestError {
    Capacity,
    Invalid,
    DuplicateKey,
}

impl CanvasRasterRequests {
    pub fn new(max_requests: usize, max_source_bytes: usize) -> Self {
        Self { requests: std::collections::VecDeque::new(), source_bytes: 0, max_requests, max_source_bytes }
    }

    pub fn collect(&mut self, surface_id: &str, layer_id: &str, source: &str) -> Result<String, CanvasRasterRequestError> {
        if !source.starts_with("data:") || surface_id.len().saturating_add(layer_id.len()).saturating_add(32) > RASTER_UPLOAD_KEY_BYTE_CAPACITY || source.len() > RASTER_UPLOAD_BYTE_CAPACITY.saturating_mul(2) {
            return Err(CanvasRasterRequestError::Invalid);
        }
        let bytes = surface_id.len().checked_add(layer_id.len()).and_then(|n| n.checked_add(source.len())).ok_or(CanvasRasterRequestError::Capacity)?;
        let total = self.source_bytes.checked_add(bytes).ok_or(CanvasRasterRequestError::Capacity)?;
        if self.requests.len() >= self.max_requests || total > self.max_source_bytes {
            return Err(CanvasRasterRequestError::Capacity);
        }
        let mut key = String::new();
        key.try_reserve("canvas-image:".len().saturating_add(surface_id.len()).saturating_add(1).saturating_add(layer_id.len())).map_err(|_| CanvasRasterRequestError::Capacity)?;
        key.push_str("canvas-image:");
        key.push_str(surface_id);
        key.push(':');
        key.push_str(layer_id);
        if self.requests.iter().any(|request| request.key == key) {
            return Err(CanvasRasterRequestError::DuplicateKey);
        }
        fn owned(value: &str) -> Result<String, CanvasRasterRequestError> {
            let mut result = String::new();
            result.try_reserve_exact(value.len()).map_err(|_| CanvasRasterRequestError::Capacity)?;
            result.push_str(value);
            Ok(result)
        }
        let request = CanvasRasterRequest { surface_id: owned(surface_id)?, layer_id: owned(layer_id)?, source: owned(source)?, key: owned(&key)? };
        self.requests.try_reserve(1).map_err(|_| CanvasRasterRequestError::Capacity)?;
        self.requests.push_back(request);
        self.source_bytes = total;
        Ok(key)
    }

    pub fn publish_next(&mut self) -> Result<bool, RasterUploadRefusal> {
        let Some(request) = self.requests.front() else { return Ok(false) };
        match queue_canvas_image_upload_sized(&request.surface_id, &request.layer_id, &request.source).0 {
            Err(RasterUploadRefusal::Busy) => Err(RasterUploadRefusal::Busy),
            result => {
                let request = self.requests.pop_front().expect("front request remains owned");
                self.source_bytes -= request.surface_id.len() + request.layer_id.len() + request.source.len();
                match result {
                    Ok(key) if key == request.key => Ok(true),
                    Ok(_) => Err(RasterUploadRefusal::Invalid("raster upload returned a different key")),
                    Err(error) => Err(error),
                }
            }
        }
    }
}
