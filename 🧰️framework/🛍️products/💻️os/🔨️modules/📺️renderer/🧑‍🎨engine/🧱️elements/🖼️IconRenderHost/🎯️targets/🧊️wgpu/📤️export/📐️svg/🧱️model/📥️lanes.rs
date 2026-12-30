//! 📥️ Caller-funded, page-segmented mesh scratch for native assembly extraction.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use ui_scene::math::MESH3D_PAGE_BYTES;
use super::Extraction;

const CHUNK: usize = 128;

struct Segment { start: usize, bytes: Vec<u8> }

#[derive(Default)]
struct Lane { chunks: Vec<Vec<Segment>>, copied: usize, initialized: bool }

#[derive(Default)]
pub(super) struct LaneAuthority {
    lanes: [Lane; 4],
    retiring: bool,
    closing: bool,
    failed: bool,
    receipt: RetainedCloneProgress,
}

impl Lane {
    fn count(&self) -> usize { self.chunks.last().map_or(0, |last| (self.chunks.len() - 1) * CHUNK + last.len()) }
    fn segment(&self, index: usize) -> Option<&Segment> { self.chunks.get(index / CHUNK)?.get(index % CHUNK) }

    fn item<const N: usize>(&self, index: u32) -> Option<[[u8; 4]; N]> {
        let offset = (index as usize).checked_mul(N.checked_mul(4)?)?;
        let end = offset.checked_add(N * 4)?;
        if end > self.copied { return None }
        let (mut low, mut high) = (0, self.count());
        while low < high {
            let mid = (low + high) / 2;
            if self.segment(mid)?.start <= offset { low = mid + 1; } else { high = mid; }
        }
        let mut segment = low.checked_sub(1)?;
        let mut position = offset;
        let mut result = [[0; 4]; N];
        for scalar in &mut result {
            for byte in scalar {
                loop {
                    let page = self.segment(segment)?;
                    if position < page.start + page.bytes.len() {
                        *byte = *page.bytes.get(position.checked_sub(page.start)?)?;
                        position += 1;
                        break;
                    }
                    segment += 1;
                }
            }
        }
        Some(result)
    }
}

impl Extraction {
    pub(in super::super) fn admit_lanes(&mut self, asset: &super::World3dMeshAsset) -> Result<(), String> {
        let count = asset.appearance.primitives().iter().try_fold(0usize, |total, primitive| total.checked_add((primitive.index_count / 3) as usize)).ok_or("icon SVG triangle count overflow")?;
        self.model.funded_triangles = Some(super::triangles::FundedTriangles::new(count)?);
        self.lane_authority = Some(LaneAuthority::default());
        Ok(())
    }

    fn lane_bytes(&self, index: usize) -> Result<usize, String> {
        let schema = self.mesh.schema().map_err(|fault| format!("icon SVG mesh schema became unavailable: {fault:?}"))?;
        let (items, width) = if index == 0 { (schema.indices, 4) } else if index == 1 { (schema.vertices, 12) } else if self.colors == Some(index) { (schema.colors, 16) } else if self.uvs == Some(index) { (schema.uvs, 8) } else { return Err("icon SVG lane was invalid".into()) };
        (items as usize).checked_mul(width).ok_or_else(|| "icon SVG lane size overflow".into())
    }

    fn lane_chunks(&self, index: usize) -> Result<usize, String> {
        let bytes = self.lane_bytes(index)?;
        let pages = bytes.div_ceil(MESH3D_PAGE_BYTES).saturating_add(usize::from(bytes > 0));
        Ok(pages.div_ceil(CHUNK))
    }

    pub(in super::super) fn lane_item<const N: usize>(&self, lane: usize, index: u32) -> Option<[[u8; 4]; N]> {
        self.lane_authority.as_ref()?.lanes.get(lane)?.item(index)
    }

    pub(in super::super) fn lane_demand(&self) -> Result<RetirementDemand, String> {
        let state = self.lane_authority.as_ref().ok_or("icon SVG lane authority was missing")?;
        if state.retiring {
            let Some(index) = self.lanes.len().checked_sub(1) else {
                return Ok(if state.closing { self.model.funded_triangles.as_ref().map_or_else(Default::default, |triangles| triangles.retirement_demand()) } else { Default::default() });
            };
            let lane = &state.lanes[index];
            let bytes = if let Some(chunk) = lane.chunks.last() {
                chunk.last().map_or(chunk.capacity() * size_of::<Segment>(), |segment| segment.bytes.capacity())
            } else { lane.chunks.capacity() * size_of::<Vec<Segment>>() };
            return Ok(RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() });
        }
        if state.failed { return Err("icon SVG lane allocation failed; close the bake".into()) }
        if self.loaded >= self.lanes.len() { return self.model.funded_triangles.as_ref().ok_or("icon SVG funded triangles were missing")?.demand() }
        let lane = &state.lanes[self.loaded];
        if !lane.initialized {
            return Ok(RetirementDemand { capacity_bytes: self.lane_chunks(self.loaded)? * size_of::<Vec<Segment>>(), depth: 1, ..Default::default() });
        }
        if lane.copied == self.lane_bytes(self.loaded)? { return Ok(Default::default()) }
        if lane.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK) {
            return Ok(RetirementDemand { capacity_bytes: CHUNK * size_of::<Segment>(), depth: 1, ..Default::default() });
        }
        if lane.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|segment| !segment.bytes.is_empty()) {
            return Ok(RetirementDemand { capacity_bytes: MESH3D_PAGE_BYTES, depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: MESH3D_PAGE_BYTES, depth: 1, ..Default::default() })
    }

    pub(in super::super) fn begin_lane_close(&mut self) {
        let state = self.lane_authority.as_mut().expect("lane authority");
        state.retiring = true;
        state.closing = true;
    }
    pub(in super::super) fn take_lane_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.lane_authority.as_mut().expect("lane authority").receipt) }

    pub(in super::super) fn lane_step(&mut self, asset: &super::World3dMeshAsset, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        self.lane_authority.as_mut().ok_or("icon SVG lane authority was missing")?.receipt = Default::default();
        if self.lane_authority.as_ref().unwrap().retiring { return self.retire_lane(effect); }
        if self.loaded >= self.lanes.len() {
            let demand = self.lane_demand()?;
            let state = self.lane_authority.as_mut().unwrap();
            let triangles = self.model.funded_triangles.as_mut().ok_or("icon SVG funded triangles were missing")?;
            if !triangles.prepare(effect, &mut state.receipt)? { return Ok(false) }
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|e| format!("{e:?}"))? { return Ok(false) }
            let before = self.model.triangle_count();
            let result = self.step(asset);
            let copied = self.model.triangle_count().checked_sub(before).ok_or("icon SVG triangle count regressed")?;
            if copied > 1 { return Err("icon SVG extraction emitted more than one triangle per turn".into()) }
            let state = self.lane_authority.as_mut().unwrap();
            state.receipt.copied_items = 1;
            state.receipt.copied_bytes = copied * size_of::<super::Triangle>();
            if result? { state.retiring = true; }
            return Ok(false);
        }
        let total = self.lane_bytes(self.loaded)?;
        let demand = self.lane_demand()?;
        let chunk_count = self.lane_chunks(self.loaded)?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|e| format!("{e:?}"))? { return Ok(false) }
        let state = self.lane_authority.as_mut().unwrap();
        state.receipt.copied_items = 1;
        let lane = &mut state.lanes[self.loaded];
        if !lane.initialized {
            let result = lane.chunks.try_reserve_exact(chunk_count);
            let actual = lane.chunks.capacity() * size_of::<Vec<Segment>>();
            *effect.actual() = Some(actual);
            state.receipt.retained_capacity_bytes = actual;
            lane.initialized = true;
            if result.is_err() || actual != demand.capacity_bytes { state.failed = true; return Err("icon SVG lane index allocation refused or differed from its quote".into()) }
            return Ok(false);
        }
        if lane.copied == total { self.loaded += 1; return Ok(false) }
        if lane.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK) {
            if lane.chunks.len() == lane.chunks.capacity() { state.failed = true; return Err("icon SVG lane index capacity was exceeded".into()) }
            let mut chunk = Vec::new();
            let result = chunk.try_reserve_exact(CHUNK);
            let actual = chunk.capacity() * size_of::<Segment>();
            *effect.actual() = Some(actual);
            state.receipt.retained_capacity_bytes = actual;
            lane.chunks.push(chunk);
            if result.is_err() || actual != demand.capacity_bytes { state.failed = true; return Err("icon SVG lane chunk allocation refused or differed from its quote".into()) }
            return Ok(false);
        }
        if lane.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|segment| !segment.bytes.is_empty()) {
            let mut bytes = Vec::new();
            let result = bytes.try_reserve_exact(MESH3D_PAGE_BYTES);
            let actual = bytes.capacity();
            *effect.actual() = Some(actual);
            state.receipt.retained_capacity_bytes = actual;
            lane.chunks.last_mut().unwrap().push(Segment { start: lane.copied, bytes });
            if result.is_err() || actual != demand.capacity_bytes { state.failed = true; return Err("icon SVG lane page allocation refused or differed from its quote".into()) }
            return Ok(false);
        }
        let bytes = &mut lane.chunks.last_mut().unwrap().last_mut().unwrap().bytes;
        let copied = self.lanes[self.loaded].0.next(|page| { bytes.extend_from_slice(page); page.len() }).map_err(|fault| format!("icon SVG mesh page read failed: {fault:?}"))?.ok_or("icon SVG mesh lane ended early")?;
        state.receipt.copied_bytes = copied;
        if copied == 0 || copied > total - lane.copied { state.failed = true; return Err("icon SVG mesh lane size changed".into()) }
        lane.copied += copied;
        Ok(false)
    }

    fn retire_lane(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        let Some(index) = self.lanes.len().checked_sub(1) else { return Ok(true) };
        let demand = self.lane_demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|e| format!("{e:?}"))? { return Ok(false) }
        let state = self.lane_authority.as_mut().unwrap();
        state.receipt.copied_items = 1;
        let lane = &mut state.lanes[index];
        if let Some(chunk) = lane.chunks.last_mut() {
            if let Some(segment) = chunk.pop() { state.receipt.released_bytes = segment.bytes.capacity(); drop(segment); }
            else { let chunk = lane.chunks.pop().unwrap(); state.receipt.released_bytes = chunk.capacity() * size_of::<Segment>(); drop(chunk); }
        } else if lane.chunks.capacity() > 0 {
            let chunks = std::mem::take(&mut lane.chunks);
            state.receipt.released_bytes = chunks.capacity() * size_of::<Vec<Segment>>();
            drop(chunks);
        } else { self.lanes.pop(); }
        Ok(false)
    }

    pub(in super::super) fn close_lanes(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        let state = self.lane_authority.as_mut().ok_or("icon SVG lane authority was missing")?;
        state.retiring = true;
        state.closing = true;
        state.receipt = Default::default();
        if !self.lanes.is_empty() { return self.retire_lane(effect) }
        if let Some(triangles) = self.model.funded_triangles.as_mut() {
            if triangles.retire(effect, &mut state.receipt)? { self.model.funded_triangles = None; }
            return Ok(false);
        }
        Ok(self.model.close_step())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_items_cross_page_and_chunk_boundaries() {
        let mut chunks = Vec::new();
        let mut first = Vec::new();
        for i in 0..CHUNK { first.push(Segment { start: i * 4, bytes: vec![i as u8; 4] }); }
        chunks.push(first);
        chunks.push(vec![Segment { start: CHUNK * 4, bytes: vec![128, 129, 130, 131] }]);
        let lane = Lane { chunks, copied: (CHUNK + 1) * 4, initialized: true };
        assert_eq!(lane.item::<2>(63), Some([[126; 4], [127; 4]]));
        assert_eq!(lane.item::<3>(42), Some([[126; 4], [127; 4], [128,129,130,131]]));
        assert_eq!(lane.item::<2>(64), None);
        let split = Lane { chunks: vec![vec![Segment { start: 0, bytes: vec![0,1,2] }, Segment { start: 3, bytes: vec![3,4,5,6,7] }]], copied: 8, initialized: true };
        assert_eq!(split.item::<2>(0), Some([[0,1,2,3],[4,5,6,7]]));
    }
}
