//! 🪙️ Caller-funded transfer of source triangle pages into one assembly frame.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::{AssemblyMerge, IconSvgAssembly, IconSvgModel, Triangle, icon_render_assembly_bounds, icon_render_validate_sources};
use super::super::super::model::triangles::FundedTriangles;
use super::super::super::request::IconRenderSourceRole;

/// 🧩️ Places ordered source triangles while funding their copied output and retirement.
pub struct IconSvgFundedAssemblyMerge {
    merge: AssemblyMerge,
    receipt: RetainedCloneProgress,
    complete: bool,
    closing: bool,
}

impl IconSvgFundedAssemblyMerge {
    /// 🎫️ Takes only subject sources whose triangles already have funded ownership.
    #[expect(clippy::result_large_err, reason = "Refusal returns all source model owners for funded retirement.")]
    pub fn new(assembly: IconSvgAssembly) -> Result<Self, (String, IconSvgAssembly)> {
        if let Err(fault) = icon_render_validate_sources(assembly.sources.iter().map(|part| &part.source)) { return Err((fault.into(), assembly)) }
        if assembly.sources.iter().any(|part| part.source.role == IconRenderSourceRole::Cutter) { return Err(("native icon cutters are not yet supported".into(), assembly)) }
        if assembly.sources.iter().any(|part| part.model.funded_triangles.is_none() || !part.model.triangles.is_empty() || part.model.frame.is_some() || part.model.section.is_some() || !part.model.sources.is_empty() || part.model.origin.is_some() || !part.model.source_triangle_ranges.is_empty()) {
            return Err(("icon SVG funded merge needs freshly extracted funded subject models".into(), assembly));
        }
        let count = assembly.sources.iter().try_fold(0usize, |total, part| total.checked_add(part.model.triangle_count()));
        let Some(count) = count else { return Err(("icon SVG triangle count overflow".into(), assembly)) };
        let triangles = match FundedTriangles::new(count) { Ok(triangles) => triangles, Err(fault) => return Err((fault, assembly)) };
        let bounds = match icon_render_assembly_bounds(assembly.sources.iter().map(|part| (part.source.transform, part.model.bounds))) { Ok(bounds) => bounds, Err(fault) => return Err((fault.into(), assembly)) };
        let mut merge = AssemblyMerge::new(assembly, bounds)?;
        merge.funded = true;
        merge.model.funded_triangles = Some(triangles);
        Ok(Self { merge, receipt: Default::default(), complete: false, closing: false })
    }

    /// 📊️ Estimated completed merge work.
    pub fn progress(&self) -> f64 { self.merge.progress().min(1.0) }

    /// 📏️ Quotes the next triangle copy or funded retirement event.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG merge receipt must be collected".into()) }
        if self.closing {
            if let Some(part) = &self.merge.current {
                return Ok(part.funded_triangles.as_ref().map_or_else(Default::default, |triangles| triangles.retirement_demand()));
            }
            if let Some(part) = self.merge.pending.front() { return Ok(part.model.triangle_retirement_demand()) }
            return Ok(self.merge.model.triangle_retirement_demand());
        }
        if let Some(part) = &self.merge.current {
            if part.layers.len() == 0 && part.primitives.len() == 0 {
                if let Some(source) = &part.funded_triangles {
                    return if part.funded_cursor < part.funded_count {
                        self.merge.model.funded_triangles.as_ref().ok_or("icon SVG funded output was missing")?.demand()
                    } else { Ok(source.retirement_demand()) };
                }
            }
        }
        Ok(Default::default())
    }

    /// 🧾️ Transfers the last triangle allocation, copy, or release receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 👣️ Advances one bounded merge event; true only after all sources were placed.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.closing { return Err("icon SVG funded merge is closing".into()) }
        if self.complete { return Ok(true) }
        let demand = self.demand()?;
        let transfer = self.merge.current.as_ref().is_some_and(|part| part.layers.len() == 0 && part.primitives.len() == 0 && part.funded_triangles.is_some());
        if !transfer {
            self.complete = self.merge.step_inner()?;
            return Ok(self.complete);
        }
        let copying = self.merge.current.as_ref().unwrap().funded_cursor < self.merge.current.as_ref().unwrap().funded_count;
        if !copying {
            let part = self.merge.current.as_mut().unwrap();
            if part.funded_triangles.as_mut().unwrap().retire(effect, &mut self.receipt)? { part.funded_triangles = None; }
            return Ok(false);
        }
        let output = self.merge.model.funded_triangles.as_mut().ok_or("icon SVG funded output was missing")?;
        if !output.prepare(effect, &mut self.receipt)? { return Ok(false) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|e| format!("{e:?}"))? { return Ok(false) }
        let part = self.merge.current.as_ref().unwrap();
        let mut triangle = *part.funded_triangles.as_ref().unwrap().get(part.funded_cursor).ok_or("icon SVG source triangle was missing")?;
        if triangle.primitive as usize >= part.primitive_count { return Err("icon SVG source primitive was missing".into()) }
        triangle.primitive = part.primitive_base.checked_add(triangle.primitive).ok_or("icon SVG primitive capacity exceeded")?;
        let origin = self.merge.model.origin.expect("assembly origin");
        triangle.points = [AssemblyMerge::mesh_point(part, origin, triangle.points[0])?, AssemblyMerge::mesh_point(part, origin, triangle.points[1])?, AssemblyMerge::mesh_point(part, origin, triangle.points[2])?];
        if part.reflected { triangle.points.swap(1, 2); }
        self.merge.model.funded_triangles.as_mut().unwrap().push(triangle)?;
        let part = self.merge.current.as_mut().unwrap();
        part.funded_cursor += 1;
        self.merge.model.source_triangle_ranges[part.source as usize].end += 1;
        self.merge.completed = self.merge.completed.saturating_add(1);
        self.receipt.copied_items = 1;
        self.receipt.copied_bytes = size_of::<Triangle>();
        Ok(false)
    }

    /// 📤️ Transfers a complete merged model, keeping its funded triangle owner.
    #[expect(clippy::result_large_err, reason = "Unfinished work retains every source and output owner.")]
    pub fn finish(mut self) -> Result<IconSvgModel, Self> {
        if self.closing || !self.complete || self.receipt != Default::default() { return Err(self) }
        Ok(self.merge.take_model().expect("complete funded model"))
    }

    /// ✅️ Whether cancellation retired every source, output and merge owner.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.merge.current.is_none() && self.merge.pending.is_empty() && self.merge.model.terminal_is_empty() && self.merge.layer_keys.is_empty() && self.merge.layers.is_empty() && self.receipt == Default::default()
    }

    /// 🛑️ Stops publication and selects retirement demands.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 🧹️ Retires one funded triangle allocation or one remaining merge owner.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.closing { return Err("icon SVG funded merge close was not started".into()) }
        if self.receipt != Default::default() { return Err("icon SVG merge receipt must be collected".into()) }
        if let Some(part) = self.merge.current.as_mut() {
            if let Some(source) = part.funded_triangles.as_mut() {
                if source.retire(effect, &mut self.receipt)? { part.funded_triangles = None; }
                return Ok(false);
            }
            return Ok(self.merge.close_inner());
        }
        if let Some(part) = self.merge.pending.front_mut() {
            let (done, receipt) = part.model.close_step_with_triangle_authority(effect)?;
            self.receipt = receipt;
            if done { self.merge.pending.pop_front(); }
            return Ok(false);
        }
        if self.merge.model.funded_triangles.is_some() {
            let (done, receipt) = self.merge.model.close_step_with_triangle_authority(effect)?;
            self.receipt = receipt;
            if done { return Ok(false) }
            return Ok(false);
        }
        Ok(self.merge.close_inner())
    }
}
