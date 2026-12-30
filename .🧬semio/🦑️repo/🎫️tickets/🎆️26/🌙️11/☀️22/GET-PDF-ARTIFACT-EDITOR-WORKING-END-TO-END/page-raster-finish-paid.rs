//! 🧪 Ticket-local candidate; effects and raster types supplied by the harness or integrating crate.
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use std::mem::size_of;

pub struct PaidFinish {
    input: Vec<[f64; 3]>,
    index: usize,
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    border: Option<[f64; 3]>,
    step: f64,
    transferred: bool,
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "PDF raster finish state is invalid") }
fn work_limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "PDF raster finish work was refused") }

impl PaidFinish {
    pub fn birth_demand(source: &PageRaster) -> Result<RetirementDemand, ValueError> {
        let capacity_bytes = source.picture.pixels.len().checked_mul(4).filter(|n| *n <= isize::MAX as usize).ok_or_else(invalid)?;
        let copy_bytes = size_of::<Option<PageRaster>>().checked_add(size_of::<Option<Self>>()).ok_or_else(invalid)?;
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() })
    }

    pub fn birth(source: &mut Option<PageRaster>, output: &mut Option<Self>, step: f64, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if cancelled { return Err(invalid()); }
        if output.is_some() || !step.is_finite() || step <= 0.0 { return Err(invalid()); }
        let source_ref = source.as_ref().ok_or_else(invalid)?;
        let demand = Self::birth_demand(source_ref)?;
        if !effect.funds(demand, 1)? { return Ok(None); }
        if demand.capacity_bytes != 0 && effect.actual().is_some() { return Err(invalid()); }
        if !effect.performed(1)? { return Err(work_limit()); }
        let mut pixels = Vec::new();
        if demand.capacity_bytes != 0 {
            *effect.actual() = Some(0);
            let layout = std::alloc::Layout::array::<u8>(demand.capacity_bytes).map_err(|_| invalid())?;
            let pointer = unsafe { std::alloc::alloc(layout) };
            if pointer.is_null() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "PDF raster output allocation refused")); }
            *effect.actual() = Some(demand.capacity_bytes);
            pixels = unsafe { Vec::from_raw_parts(pointer, 0, demand.capacity_bytes) };
        }
        let raster = source.take().expect("funded original remains present");
        let picture = raster.picture;
        *output = Some(Self { input: picture.pixels, index: 0, pixels, width: picture.width, height: picture.height, border: raster.border, step, transferred: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() }))
    }

    pub fn is_complete(&self) -> bool { self.index == self.input.len() }
    pub fn advance(&mut self, maximum_pixels: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if cancelled || self.transferred { return Err(invalid()); }
        let grant = effect.grant();
        let count = self.input.len().saturating_sub(self.index).min(maximum_pixels).min(grant.maximum_copy_bytes / 4).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
        if count == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
        let copied_bytes = count.checked_mul(4).ok_or_else(invalid)?;
        let work = u64::try_from(count).map_err(|_| invalid())?;
        if !effect.funds(RetirementDemand { copy_bytes: copied_bytes, depth: 1, ..Default::default() }, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(work_limit()); }
        let end = self.index + count;
        while self.index < end {
            let pixel = self.input[self.index];
            let (column, row) = (self.index % self.width, self.index / self.width);
            let framed = column == 0 || row == 0 || column + 1 == self.width || row + 1 == self.height;
            let [r, g, b] = self.border.filter(|_| framed).unwrap_or(pixel)
                .map(|value| ((value * 255.0 / self.step).round() * self.step).clamp(0.0, 255.0) as u8);
            self.pixels.extend_from_slice(&[r, g, b, 255]);
            self.index += 1;
        }
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }))
    }

    pub fn handoff_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<semio_framework_pixels::RasterImage>>() + size_of::<Vec<u8>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }
    pub fn handoff(&mut self, output: &mut Option<semio_framework_pixels::RasterImage>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if cancelled || !self.is_complete() || self.transferred || output.is_some() { return Err(invalid()); }
        let demand = Self::handoff_demand();
        if !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(work_limit()); }
        *output = Some(semio_framework_pixels::RasterImage { width: self.width as u32, height: self.height as u32, pixels: std::mem::take(&mut self.pixels) });
        self.transferred = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}
