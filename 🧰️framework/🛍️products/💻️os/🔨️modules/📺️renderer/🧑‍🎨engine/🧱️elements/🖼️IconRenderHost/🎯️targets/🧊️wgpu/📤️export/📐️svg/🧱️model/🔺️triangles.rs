//! 🔺️ Caller-funded, page-segmented extracted triangle ownership.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::Triangle;

const PAGE: usize = 256;
const CHUNK: usize = 128;
const LIMIT: usize = 1_000_000;

pub(in super::super) struct FundedTriangles {
    chunks: Vec<Vec<Vec<Triangle>>>,
    limit: usize,
    len: usize,
    initialized: bool,
    failed: bool,
}

impl FundedTriangles {
    pub(in super::super) fn new(limit: usize) -> Result<Self, String> {
        if limit > LIMIT { return Err("icon SVG funded triangle count exceeded its admission limit".into()) }
        Ok(Self { chunks: Vec::new(), limit, len: 0, initialized: false, failed: false })
    }

    pub(in super::super) fn len(&self) -> usize { self.len }
    pub(in super::super) fn get(&self, index: usize) -> Option<&Triangle> {
        let page = index / PAGE;
        self.chunks.get(page / CHUNK)?.get(page % CHUNK)?.get(index % PAGE)
    }

    pub(in super::super) fn demand(&self) -> Result<RetirementDemand, String> {
        if self.failed { return Err("icon SVG triangle allocation failed; close the bake".into()) }
        if self.len >= self.limit { return Ok(RetirementDemand { copy_bytes: size_of::<Triangle>(), depth: 1, ..Default::default() }) }
        let capacity_bytes = if !self.initialized {
            self.limit.div_ceil(PAGE).div_ceil(CHUNK) * size_of::<Vec<Vec<Triangle>>>()
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            CHUNK * size_of::<Vec<Triangle>>()
        } else if self.chunks.last().and_then(|chunk| chunk.last()).is_none_or(|page| page.len() == PAGE) {
            PAGE * size_of::<Triangle>()
        } else { 0 };
        Ok(RetirementDemand { capacity_bytes, copy_bytes: if capacity_bytes == 0 { size_of::<Triangle>() } else { 0 }, depth: 1, ..Default::default() })
    }

    pub(in super::super) fn prepare(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        let demand = self.demand()?;
        if demand.capacity_bytes == 0 { return Ok(true) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|e| format!("{e:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        let (actual, okay) = if !self.initialized {
            let count = self.limit.div_ceil(PAGE).div_ceil(CHUNK);
            let result = self.chunks.try_reserve_exact(count);
            self.initialized = true;
            (self.chunks.capacity() * size_of::<Vec<Vec<Triangle>>>(), result.is_ok())
        } else if self.chunks.last().is_none_or(|chunk| chunk.len() == CHUNK && chunk.last().is_some_and(|page| page.len() == PAGE)) {
            if self.chunks.len() == self.chunks.capacity() { self.failed = true; return Err("icon SVG triangle index capacity was exceeded".into()) }
            let mut chunk = Vec::new();
            let result = chunk.try_reserve_exact(CHUNK);
            let actual = chunk.capacity() * size_of::<Vec<Triangle>>();
            self.chunks.push(chunk);
            (actual, result.is_ok())
        } else {
            let mut page = Vec::new();
            let result = page.try_reserve_exact(PAGE);
            let actual = page.capacity() * size_of::<Triangle>();
            self.chunks.last_mut().expect("triangle chunk").push(page);
            (actual, result.is_ok())
        };
        *effect.actual() = Some(actual);
        receipt.retained_capacity_bytes = actual;
        if !okay || actual != demand.capacity_bytes { self.failed = true; return Err("icon SVG triangle allocation refused or differed from its quote".into()) }
        Ok(false)
    }

    pub(in super::super) fn push(&mut self, triangle: Triangle) -> Result<(), String> {
        if self.failed || self.len >= self.limit { return Err("icon SVG triangle count exceeded its admission".into()) }
        let page = self.chunks.last_mut().and_then(|chunk| chunk.last_mut()).ok_or("icon SVG triangle page was not admitted")?;
        if page.len() == page.capacity() { return Err("icon SVG triangle page was not admitted".into()) }
        page.push(triangle);
        self.len += 1;
        Ok(())
    }

    pub(in super::super) fn retirement_demand(&self) -> RetirementDemand {
        let bytes = if let Some(chunk) = self.chunks.last() {
            chunk.last().map_or(chunk.capacity() * size_of::<Vec<Triangle>>(), |page| page.capacity() * size_of::<Triangle>())
        } else { self.chunks.capacity() * size_of::<Vec<Vec<Triangle>>>() };
        RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() }
    }

    pub(in super::super) fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, String> {
        if self.chunks.is_empty() && self.chunks.capacity() == 0 { return Ok(true) }
        let demand = self.retirement_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|e| format!("{e:?}"))? { return Ok(false) }
        receipt.copied_items = 1;
        if let Some(chunk) = self.chunks.last_mut() {
            if let Some(page) = chunk.pop() {
                self.len -= page.len();
                receipt.released_bytes = page.capacity() * size_of::<Triangle>();
                drop(page);
            } else {
                let chunk = self.chunks.pop().unwrap();
                receipt.released_bytes = chunk.capacity() * size_of::<Vec<Triangle>>();
                drop(chunk);
            }
        } else {
            let chunks = std::mem::take(&mut self.chunks);
            receipt.released_bytes = chunks.capacity() * size_of::<Vec<Vec<Triangle>>>();
            drop(chunks);
        }
        Ok(false)
    }
}
