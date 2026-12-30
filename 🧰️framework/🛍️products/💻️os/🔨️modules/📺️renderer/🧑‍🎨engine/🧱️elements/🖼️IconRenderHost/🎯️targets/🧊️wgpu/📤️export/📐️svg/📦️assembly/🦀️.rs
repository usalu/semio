//! 📦️ Bounded extraction of an ordered set of source-owned SVG models.

use infinite_world::world::World3dMeshAsset;
use crate::request::{icon_render_assembly_bounds, icon_render_validate_sources, IconRenderSourceFields};
use super::model::{Extraction, IconSvgModel};

#[path = "🧮️merge.rs"]
pub(super) mod merge;
#[cfg(not(target_arch = "wasm32"))]
pub use merge::IconSvgFundedAssemblyMerge;

/// 🧱️ One admitted source and its decoded asset owner.
pub struct IconSvgAssemblyInput {
    pub source: IconRenderSourceFields,
    pub asset: World3dMeshAsset,
}

/// 🚫️ Refused inputs remain owned by the caller for bounded retirement.
pub struct IconSvgAssemblyRejected {
    pub fault: &'static str,
    pub sources: Vec<IconSvgAssemblyInput>,
}

impl IconSvgAssemblyRejected {
    /// 🧹️ Retires one bounded portion of refused asset custody.
    pub fn close_step(&mut self) -> bool {
        let Some(input) = self.sources.last_mut() else { return true };
        if input.asset.close_step() { self.sources.pop(); }
        false
    }
}

/// 🧩️ One detached model and its original placement, opacity and stable identity.
pub struct IconSvgAssemblyPart {
    pub source: IconRenderSourceFields,
    pub model: IconSvgModel,
    pub world_bounds: ([f64; 3], [f64; 3]),
}

/// 🗂️ Ordered extracted models; geometry stays in each source's local frame.
#[derive(Default)]
pub struct IconSvgAssembly {
    pub sources: Vec<IconSvgAssemblyPart>,
    pub bounds: Option<([f64; 3], [f64; 3])>,
}

impl IconSvgAssembly {
    /// 📏️ Quotes the next funded triangle retirement turn.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn triangle_retirement_demand(&self) -> semio_framework_value::RetirementDemand {
        self.sources.last().map_or_else(Default::default, |part| part.model.triangle_retirement_demand())
    }

    /// 🧹️ Retires one source model while charging its triangle owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn close_step_with_triangle_authority(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::retained_clone::RetainedCloneProgress), String> {
        let Some(part) = self.sources.last_mut() else { self.bounds = None; return Ok((true, Default::default())) };
        let (done, receipt) = part.model.close_step_with_triangle_authority(effect)?;
        if done { self.sources.pop(); if self.sources.is_empty() { self.bounds = None; } }
        Ok((false, receipt))
    }

    /// 🧹️ Retires one bounded portion of the retained models.
    pub fn close_step(&mut self) -> bool {
        let Some(part) = self.sources.last_mut() else { self.bounds = None; return true };
        if part.model.close_step() {
            self.sources.pop();
            if self.sources.is_empty() { self.bounds = None; }
        }
        false
    }
}

struct Work {
    source: Option<IconRenderSourceFields>,
    asset: World3dMeshAsset,
}

/// 🪜️ Extracts one source at a time; work follows the existing per-source metadata admission and bounded page, triangle, edge and texture steps.
pub struct IconSvgAssemblyBake {
    pending: Vec<IconSvgAssemblyInput>,
    current: Option<Work>,
    extraction: Option<Extraction>,
    assembly: IconSvgAssembly,
    total: usize,
    closing: bool,
    #[cfg(not(target_arch = "wasm32"))]
    admitted_lanes: bool,
    #[cfg(not(target_arch = "wasm32"))]
    lane_receipt: semio_framework_value::retained_clone::RetainedCloneProgress,
}

impl IconSvgAssemblyBake {
    /// 🎫️ Admits every source before taking custody of its asset.
    pub fn new(mut sources: Vec<IconSvgAssemblyInput>) -> Result<Self, IconSvgAssemblyRejected> {
        if let Err(fault) = icon_render_validate_sources(sources.iter().map(|input| &input.source)) {
            return Err(IconSvgAssemblyRejected { fault, sources });
        }
        let total = sources.len();
        sources.reverse();
        let pending = sources;
        Ok(Self { pending, current: None, extraction: None, assembly: IconSvgAssembly::default(), total, closing: false,
            #[cfg(not(target_arch = "wasm32"))] admitted_lanes: false,
            #[cfg(not(target_arch = "wasm32"))] lane_receipt: Default::default() })
    }

    /// 🧾️ Whether every held source and detached model has been retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.pending.is_empty() && self.current.is_none() && self.extraction.is_none() && self.assembly.sources.is_empty()
    }

    /// 📊️ Fully extracted sources and total sources, in input order.
    pub fn progress(&self) -> (usize, usize) { (self.assembly.sources.len(), self.total) }

    /// 👣️ Advances bounded extraction and retirement; true once the assembly can be taken.
    pub fn step(&mut self) -> Result<bool, String> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.admitted_lanes { return Err("icon SVG bake requires its lane authority".into()) }
        self.advance(None)
    }

    /// 🎫️ Starts an assembly whose mesh lanes and triangles require caller authority.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new_with_extraction_authority(sources: Vec<IconSvgAssemblyInput>) -> Result<Self, IconSvgAssemblyRejected> {
        let mut bake = Self::new(sources)?;
        bake.admitted_lanes = true;
        Ok(bake)
    }

    /// 📏️ Quotes the next mesh-lane or triangle turn; other extraction owners are not yet charged.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn extraction_demand(&self) -> Result<semio_framework_value::RetirementDemand, String> {
        if !self.admitted_lanes { return Err("icon SVG lane authority was not selected".into()) }
        self.extraction.as_ref().map_or_else(|| Ok(Default::default()), |extraction| extraction.lane_demand())
    }

    /// 🧾️ Transfers the last mesh-lane or triangle receipt to the caller's authority.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn take_extraction_receipt(&mut self) -> semio_framework_value::retained_clone::RetainedCloneProgress {
        std::mem::take(&mut self.lane_receipt)
    }

    /// 👣️ Advances extraction with caller-funded mesh lanes and triangles.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn step_with_extraction_authority(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.admitted_lanes { return Err("icon SVG lane authority was not selected".into()) }
        if self.lane_receipt != Default::default() { return Err("icon SVG lane receipt must be collected".into()) }
        self.advance(Some(effect))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn advance(&mut self, effect: Option<&mut semio_framework_value::RetainedAllocationEffect<'_>>) -> Result<bool, String> {
        self.advance_inner(effect)
    }

    #[cfg(target_arch = "wasm32")]
    fn advance(&mut self, _: Option<()>) -> Result<bool, String> { self.advance_inner() }

    #[cfg(not(target_arch = "wasm32"))]
    fn advance_inner(&mut self, mut effect: Option<&mut semio_framework_value::RetainedAllocationEffect<'_>>) -> Result<bool, String> {
        if self.closing { return Err("icon SVG assembly is closing".into()) }
        if self.current.is_none() {
            self.current = self.pending.pop().map(|input| Work { source: Some(input.source), asset: input.asset });
            if self.current.is_none() { return Ok(true) }
        }
        let work = self.current.as_mut().expect("current source");
        if work.source.is_none() {
            if work.asset.close_step() { self.current = None; }
            return Ok(false);
        }
        if self.extraction.is_none() {
            let mut extraction = Extraction::new(&work.asset)?;
            if self.admitted_lanes { extraction.admit_lanes(&work.asset)?; }
            self.extraction = Some(extraction);
            return Ok(false);
        }
        let extraction = self.extraction.as_mut().expect("current extraction");
        let complete = if self.admitted_lanes {
            let result = extraction.lane_step(&work.asset, effect.as_deref_mut().ok_or("icon SVG lane authority was missing")?);
            self.lane_receipt = extraction.take_lane_receipt();
            result?
        } else { extraction.step(&work.asset)? };
        if complete {
            let extraction = self.extraction.as_ref().expect("current extraction");
            let transform = work.source.as_ref().expect("current source").transform;
            let bounds = icon_render_assembly_bounds([(transform, extraction.model.bounds)]).map_err(str::to_owned)?.expect("one source bounds");
            if let Some((minimum, maximum)) = &mut self.assembly.bounds {
                for axis in 0..3 { minimum[axis] = minimum[axis].min(bounds.0[axis]); maximum[axis] = maximum[axis].max(bounds.1[axis]); }
            } else {
                self.assembly.bounds = Some(bounds);
            }
            let extraction = self.extraction.take().expect("current extraction");
            self.assembly.sources.push(IconSvgAssemblyPart { source: work.source.take().expect("current source"), model: extraction.model, world_bounds: bounds });
        }
        Ok(false)
    }


    #[cfg(target_arch = "wasm32")]
    fn advance_inner(&mut self) -> Result<bool, String> {
        if self.closing { return Err("icon SVG assembly is closing".into()) }
        if self.current.is_none() {
            self.current = self.pending.pop().map(|input| Work { source: Some(input.source), asset: input.asset });
            if self.current.is_none() { return Ok(true) }
        }
        let work = self.current.as_mut().expect("current source");
        if work.source.is_none() {
            if work.asset.close_step() { self.current = None; }
            return Ok(false);
        }
        if self.extraction.is_none() {
            self.extraction = Some(Extraction::new(&work.asset)?);
            return Ok(false);
        }
        if self.extraction.as_mut().expect("current extraction").step(&work.asset)? {
            let extraction = self.extraction.as_ref().expect("current extraction");
            let transform = work.source.as_ref().expect("current source").transform;
            let bounds = icon_render_assembly_bounds([(transform, extraction.model.bounds)]).map_err(str::to_owned)?.expect("one source bounds");
            if let Some((minimum, maximum)) = &mut self.assembly.bounds {
                for axis in 0..3 { minimum[axis] = minimum[axis].min(bounds.0[axis]); maximum[axis] = maximum[axis].max(bounds.1[axis]); }
            } else {
                self.assembly.bounds = Some(bounds);
            }
            let extraction = self.extraction.take().expect("current extraction");
            self.assembly.sources.push(IconSvgAssemblyPart { source: work.source.take().expect("current source"), model: extraction.model, world_bounds: bounds });
        }
        Ok(false)
    }

    /// 📤️ Takes a completed assembly or returns the still-owned work unchanged.
    #[expect(clippy::result_large_err, reason = "Unfinished extraction returns all asset and model owners for bounded retirement.")]
    pub fn finish(mut self) -> Result<IconSvgAssembly, Self> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.lane_receipt != Default::default() { return Err(self) }
        if self.closing || self.current.is_some() || !self.pending.is_empty() || self.extraction.is_some() { return Err(self) }
        Ok(std::mem::take(&mut self.assembly))
    }

    /// 🧹️ Cancels and retires one bounded portion of all held assets and models.
    pub fn close_step(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.admitted_lanes { return false }
        self.close_unadmitted()
    }

    /// 🛑️ Stops the bake and selects release quotes for its retained owners.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn begin_extraction_close(&mut self) -> Result<(), String> {
        if !self.admitted_lanes { return Err("icon SVG lane authority was not selected".into()) }
        self.closing = true;
        if let Some(extraction) = self.extraction.as_mut() { extraction.begin_lane_close(); }
        Ok(())
    }

    /// 🧹️ Retires charged lanes and triangles before releasing remaining source owners.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn close_step_with_extraction_authority(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.admitted_lanes { return Err("icon SVG lane authority was not selected".into()) }
        if self.lane_receipt != Default::default() { return Err("icon SVG lane receipt must be collected".into()) }
        self.begin_extraction_close()?;
        if let Some(extraction) = self.extraction.as_mut() {
            let result = extraction.close_lanes(effect);
            self.lane_receipt = extraction.take_lane_receipt();
            if result? { self.extraction = None; }
            return Ok(false);
        }
        Ok(self.close_unadmitted())
    }

    fn close_unadmitted(&mut self) -> bool {
        self.closing = true;
        if let Some(extraction) = self.extraction.as_mut() {
            if extraction.model.close_step() { self.extraction = None; }
            return false;
        }
        if self.current.is_none() { self.current = self.pending.pop().map(|input| Work { source: Some(input.source), asset: input.asset }); }
        if let Some(work) = self.current.as_mut() {
            if work.asset.close_step() { self.current = None; }
            return false;
        }
        self.assembly.close_step()
    }
}
