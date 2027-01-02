//! 🧩️ Turns completed contiguous RGBA8 output into funded display pages.
use super::{Orientation,PagedRaster,PixelProgress,RasterImage,validate_image};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_value_persistent::list::{PagedListReservationFailure,PagedListReservationOutcome};
use std::mem::size_of;

const SAMPLE_BYTES:usize=size_of::<[u8;4]>();
const COPY_CHUNK:usize=4096/SAMPLE_BYTES;

/// 🖼️ Copies pixels in bounded turns. Retire this job after transferring the new raster or cancelling the copy.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPagingJob{
    source:RasterImage,
    orientation:Orientation,
    output:Option<PagedRaster>,
}

impl RasterPagingJob{
    /// 💳️ Quotes the contiguous owner transfer into a new paging job.
    pub fn admission_demand()->(RetirementDemand,u64){
        let copy_bytes=size_of::<Option<RasterImage>>()+size_of::<Self>();
        (RetirementDemand{copy_bytes,depth:1,..Default::default()},copy_bytes as u64)
    }
    /// 📥️ Moves a validated contiguous owner only after the transfer is funded.
    pub fn admit(source:&mut Option<RasterImage>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        Self::admit_oriented(source,Orientation::NoTransforms,effect)
    }

    /// 🧭️ Emits upright pages without first allocating a second contiguous raster.
    pub fn admit_oriented(source:&mut Option<RasterImage>,orientation:Orientation,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        let image=source.as_ref().ok_or_else(||ValueError::invariant("Raster paging requires a source"))?;
        let (demand,work)=Self::admission_demand();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
        validate_image(image).map_err(|error|ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))?;
        if !effect.performed(work)?{return Ok(None)}
        let (width,height)=orientation.upright_extent(image.width as usize,image.height as usize);
        let output=PagedRaster{width:width as u32,height:height as u32,..Default::default()};
        let source=source.take().ok_or_else(||ValueError::invariant("Raster paging lost its source"))?;
        Ok(Some((Self{source,orientation,output:Some(output)},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
    }

    /// 📊️ Reports the copied and total samples, including after result transfer.
    pub fn progress(&self)->PixelProgress{
        let total=self.source.pixels.len()/SAMPLE_BYTES;
        let completed=self.output.as_ref().map_or(total,|image|image.samples.len());
        PixelProgress{completed,total,done:completed==total}
    }

    /// 📏️ Quotes the minimum next page reservation or single-sample copy.
    pub fn next_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.progress().done{return Ok(Default::default())}
        let samples=&self.output.as_ref().ok_or_else(||ValueError::invariant("Raster paging lost its output"))?.samples;
        if samples.has_reserved_slot(){
            return Ok((samples.push_reserved_source_demand()?,samples.push_reserved_source_work_demand()?.saturating_add(if self.orientation==Orientation::NoTransforms{SAMPLE_BYTES as u64}else{32})));
        }
        Ok((RetirementDemand{
            copy_bytes:samples.next_reserve_copy_byte_demand()?,
            capacity_bytes:samples.next_allocation_bytes()?,
            depth:samples.next_reserve_depth_demand()?,
            ..Default::default()
        },samples.reserve_one_work_demand()?))
    }

    /// ➡️ Reserves one page or copies a funded slice within the current page.
    pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        let progress=self.progress();
        if progress.done{return Ok(Default::default())}
        let (demand,work)=self.next_demand()?;
        let grant=effect.grant();
        let available=effect.remaining_work_units()?;
        if !retained_clone_grant_admits(grant,demand)||available<work{return Ok(Default::default())}
        let output=self.output.as_mut().ok_or_else(||ValueError::invariant("Raster paging lost its output"))?;
        let width=output.width as usize;
        let samples=&mut output.samples;
        if !samples.has_reserved_slot(){
            return match samples.reserve_one_funded(effect).result{
                Ok(PagedListReservationOutcome::Denied)=>Ok(Default::default()),
                Ok(PagedListReservationOutcome::Ready(receipt))=>Ok(receipt),
                Err(PagedListReservationFailure::Work(error))=>Err(error),
                Err(PagedListReservationFailure::Allocation{error,copied_bytes})=>
                    Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,error.reason).with_retained_progress(RetainedCloneProgress{
                        copied_items:usize::from(copied_bytes>0||error.allocated_bytes>0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()
                    })),
            };
        }
        let start=progress.completed;
        let page_end=samples.whole_page_extent(start+1);
        let oriented=self.orientation!=Orientation::NoTransforms;
        let (copy_per_extra,work_per_extra)=if oriented{(demand.copy_bytes,work)}else{(SAMPLE_BYTES,SAMPLE_BYTES as u64)};
        let count=(page_end-start).min(samples.reserved_slots()).min(progress.total-start).min(COPY_CHUNK).min(grant.maximum_items)
            .min(1+(grant.maximum_copy_bytes-demand.copy_bytes)/copy_per_extra)
            .min(usize::try_from(1+(available-work)/work_per_extra).unwrap_or(usize::MAX));
        if count==0{return Ok(Default::default())}
        let extra=(count-1)*copy_per_extra;
        if !effect.performed(work+(count-1) as u64*work_per_extra)?{return Ok(Default::default())}
        let (pixels,_)=self.source.pixels.as_chunks::<SAMPLE_BYTES>();
        if oriented{
            let (source_width,source_height)=(self.source.width as usize,self.source.height as usize);
            for index in start..start+count{
                let (x,y)=self.orientation.source_pixel(index%width,index/width,source_width,source_height);
                samples.push_reserved(pixels[y*source_width+x]).map_err(|_|ValueError::invariant("Oriented copy exceeded its reserved page"))?;
            }
        }else if samples.extend_reserved_from_slice(&pixels[start..start+count])!=count{
            return Err(ValueError::invariant("Raster copy exceeded its reserved page"))
        }
        Ok(RetainedCloneProgress{copied_items:count,copied_bytes:demand.copy_bytes+extra,..Default::default()})
    }

    /// ✅️ Whether the job still owns its completed result.
    pub fn result_available(&self)->bool{self.progress().done&&self.output.is_some()}

    /// 📏️ Quotes the final paged raster transfer.
    pub fn result_demand()->(RetirementDemand,u64){
        let copy_bytes=size_of::<Option<PagedRaster>>()+size_of::<PagedRaster>();
        (RetirementDemand{copy_bytes,depth:1,..Default::default()},copy_bytes as u64)
    }

    /// 📤️ Transfers the finished paged raster exactly once and keeps the original available for funded retirement.
    pub fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PagedRaster,RetainedCloneProgress)>,ValueError>{
        if !self.result_available(){return Err(ValueError::invariant("Paged raster result is unavailable"))}
        let (demand,work)=Self::result_demand();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
        if !effect.performed(work)?{return Ok(None)}
        Ok(self.output.take().map(|output|(output,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
    }
}

#[cfg(test)]
#[path="🧪️paging/🦀️.rs"]
mod tests;
