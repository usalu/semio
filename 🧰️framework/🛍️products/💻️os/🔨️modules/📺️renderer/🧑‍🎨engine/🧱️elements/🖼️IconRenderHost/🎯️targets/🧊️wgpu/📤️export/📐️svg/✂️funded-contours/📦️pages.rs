//! 📦️ Individually funded pages for contour topology and path output.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};

const PAGE: usize = 128;
const CHUNK: usize = 128;

pub(super) struct Pages<T: Copy> { chunks: Vec<Vec<Vec<T>>>, len: usize, limit: usize, initialized: bool, failed: bool }
impl<T: Copy> Pages<T> {
    pub fn new(limit: usize) -> Self { Self { chunks: Vec::new(), len: 0, limit, initialized: false, failed: false } }
    pub fn len(&self) -> usize { self.len }
    pub fn get(&self, index: usize) -> Option<&T> { let page = index / PAGE; self.chunks.get(page / CHUNK)?.get(page % CHUNK)?.get(index % PAGE) }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> { let page = index / PAGE; self.chunks.get_mut(page / CHUNK)?.get_mut(page % CHUNK)?.get_mut(index % PAGE) }
    pub fn empty(&self) -> bool { self.chunks.is_empty() && self.chunks.capacity() == 0 }
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.failed { return Err("icon SVG contour allocation failed; close the work".into()) }
        if self.len >= self.limit { return Err("icon SVG contour page extent exceeded".into()) }
        let capacity_bytes = if !self.initialized { self.limit.div_ceil(PAGE).div_ceil(CHUNK) * size_of::<Vec<Vec<T>>>() }
        else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) { CHUNK * size_of::<Vec<T>>() }
        else if self.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|page| page.len() == PAGE) { PAGE * size_of::<T>() }
        else { 0 };
        Ok(RetirementDemand { capacity_bytes, copy_bytes: if capacity_bytes == 0 { size_of::<T>() } else { 0 }, depth: 1, ..Default::default() })
    }
    pub fn prepare(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        let demand = self.demand()?;
        if demand.capacity_bytes == 0 { return Ok(true) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        let (actual, okay) = if !self.initialized {
            let result = self.chunks.try_reserve_exact(self.limit.div_ceil(PAGE).div_ceil(CHUNK)); self.initialized = true;
            (self.chunks.capacity() * size_of::<Vec<Vec<T>>>(), result.is_ok())
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            if self.chunks.len() == self.chunks.capacity() { self.failed = true; return Err("icon SVG contour index exceeded".into()) }
            let mut chunk = Vec::new(); let result = chunk.try_reserve_exact(CHUNK); let actual = chunk.capacity() * size_of::<Vec<T>>(); self.chunks.push(chunk); (actual, result.is_ok())
        } else {
            let mut page = Vec::new(); let result = page.try_reserve_exact(PAGE); let actual = page.capacity() * size_of::<T>(); self.chunks.last_mut().expect("contour chunk").push(page); (actual, result.is_ok())
        };
        *effect.actual() = Some(actual); receipt.retained_capacity_bytes = actual;
        if !okay || actual != demand.capacity_bytes { self.failed = true; return Err("icon SVG contour allocation refused or differed from its quote".into()) }
        Ok(false)
    }
    pub fn push(&mut self, value: T) -> Result<(), String> {
        if self.failed || self.len >= self.limit { return Err("icon SVG contour extent exceeded".into()) }
        let page = self.chunks.last_mut().and_then(|chunk| chunk.last_mut()).ok_or("icon SVG contour page was not admitted")?;
        if page.len() == page.capacity() { return Err("icon SVG contour page was not admitted".into()) }
        page.push(value); self.len += 1; Ok(())
    }
    pub fn retirement_demand(&self) -> RetirementDemand {
        let bytes = if let Some(chunk) = self.chunks.last() { chunk.last().map_or(chunk.capacity() * size_of::<Vec<T>>(), |page| page.capacity() * size_of::<T>()) } else { self.chunks.capacity() * size_of::<Vec<Vec<T>>>() };
        RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() }
    }
    pub fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        if self.empty() { return Ok(true) }
        let demand = self.retirement_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        if let Some(chunk) = self.chunks.last_mut() {
            if let Some(page) = chunk.pop() { self.len -= page.len(); receipt.released_bytes = page.capacity() * size_of::<T>(); drop(page); }
            else { let chunk = self.chunks.pop().unwrap(); receipt.released_bytes = chunk.capacity() * size_of::<Vec<T>>(); drop(chunk); }
        } else { let chunks = std::mem::take(&mut self.chunks); receipt.released_bytes = chunks.capacity() * size_of::<Vec<Vec<T>>>(); drop(chunks); }
        Ok(false)
    }
}
