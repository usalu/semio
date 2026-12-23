//! 🔣️ Fixed-size original Rectangle pack and its canonical engine key.
use super::kernel_trait_and_engine::StoredNode;
use super::{Affine2D, DrawingEngine, DrawingKind, DrawingNode};
use semio_framework_2d_compute::Engine as _;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

const PACK_CAPACITY: usize = 512;

struct Buffer<'a> {
    bytes: &'a mut [u8; PACK_CAPACITY],
    len: usize,
}
impl std::io::Write for Buffer<'_> {
    fn write(&mut self, input: &[u8]) -> std::io::Result<usize> {
        let end = self.len.checked_add(input.len()).filter(|end| *end <= self.bytes.len()).ok_or(std::io::ErrorKind::WriteZero)?;
        self.bytes[self.len..end].copy_from_slice(input);
        self.len = end;
        Ok(input.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// 📦️ A resident bounded encoding; publication and retirement require original Work.
pub struct RectanglePack {
    rect: [f64; 4],
    bytes: [u8; PACK_CAPACITY],
    len: usize,
    key: Option<semio_framework_2d_compute::EngineKey>,
    closed: bool,
}
impl RectanglePack {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { rect: [x, y, width, height], bytes: [0; PACK_CAPACITY], len: 0, key: None, closed: false }
    }
    pub fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: PACK_CAPACITY + std::mem::size_of::<Option<semio_framework_2d_compute::EngineKey>>() + std::mem::size_of::<usize>(), depth: 1, ..Default::default() }
    }
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if self.closed {
            return Err(ValueError::invariant("closed rectangle pack cannot advance"));
        }
        if self.key.is_some() {
            return Ok((true, Default::default()));
        }
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), Self::demand()) || effect.remaining_work_units()? < 1 {
            return Ok((false, Default::default()));
        }
        if !effect.performed(1)? {
            return Err(ValueError::invariant("rectangle encoding work was refused after preflight"));
        }
        let [x, y, width, height] = self.rect;
        let node = StoredNode { kind: DrawingKind::Rect, node: DrawingNode::Rect { x, y, width, height }, transform: Affine2D::identity(), fill: None, stroke: None, clip: None, opacity: 1.0, fill_rule: None, miter_limit: None };
        let mut output = Buffer { bytes: &mut self.bytes, len: 0 };
        serde_json::to_writer(&mut output, &node).map_err(|_| ValueError::invariant("rectangle pack exceeded fixed wire bound"))?;
        self.len = output.len;
        self.key = Some(semio_framework_2d_compute::EngineCache::engine_key(DrawingEngine::ENGINE_ID, &self.bytes[..self.len]));
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: self.len + std::mem::size_of::<Option<semio_framework_2d_compute::EngineKey>>() + std::mem::size_of::<usize>(), ..Default::default() }))
    }
    pub fn bytes(&self) -> Option<&[u8]> {
        self.key.as_ref().map(|_| &self.bytes[..self.len])
    }
    pub fn key(&self) -> Option<semio_framework_2d_compute::EngineKey> {
        self.key
    }
    /// 📤️ Transfers a bounded pack into the caller's resident admission slot.
    pub fn take_payload(&mut self, output: &mut Option<([u8; PACK_CAPACITY], usize)>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if output.is_some() || self.closed || self.key.is_none() {
            return Err(ValueError::invariant("rectangle payload transfer has no vacant live recipient"));
        }
        let demand =
            RetirementDemand { copy_bytes: std::mem::size_of::<Option<([u8; PACK_CAPACITY], usize)>>() + std::mem::size_of::<Option<semio_framework_2d_compute::EngineKey>>() + std::mem::size_of::<usize>() + 1, depth: 1, ..Default::default() };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 {
            return Ok((false, Default::default()));
        }
        if !effect.performed(1)? {
            return Err(ValueError::invariant("rectangle transfer work was refused after preflight"));
        }
        *output = Some((self.bytes, self.len));
        self.key = None;
        self.len = 0;
        self.closed = true;
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if self.closed {
            return Ok((true, Default::default()));
        }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_2d_compute::EngineKey>>() + std::mem::size_of::<usize>() + 1, depth: 1, ..Default::default() };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 {
            return Ok((false, Default::default()));
        }
        if !effect.performed(1)? {
            return Err(ValueError::invariant("rectangle close work was refused after preflight"));
        }
        self.key = None;
        self.len = 0;
        self.closed = true;
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
