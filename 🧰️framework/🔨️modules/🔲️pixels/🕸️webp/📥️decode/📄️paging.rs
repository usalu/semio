//! 🧩️ Funded still-WebP input, decode and paged output under one owner.
use super::{DecodeError,ResumableDecode,WebpDecodeJob};
use semio_framework_pixels_decode_turn::DecodeProgress;
use semio_framework_pixels_raster::{EncodedOrientationCursor,MAX_IMAGE_PIXELS,PagedRaster,PixelProgress,RasterImage,RasterPagingJob};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,paged::{ByteReadSource,PagedBytes},retained_clone::retained_clone_grant_admits,retirement::controlled::ControlledRetirement};
use std::mem::size_of;

type Decoder<const N:usize>=WebpDecodeJob<PagedBytes<N>>;
const RASTER_PLACEMENT:usize=size_of::<Option<RasterImage>>()+size_of::<Option<EncodedOrientationCursor>>();
const PAGING_PLACEMENT:usize=size_of::<Option<RasterPagingJob>>();

/// 🎞️ Holds the exact source and its decode scratch until controlled retirement after result transfer or cancellation.
#[derive(semio_framework_value::RetireOwned)]
pub struct PagedWebpDecodeJob<const N:usize>{
    decoder:Decoder<N>,
    pending:Option<RasterImage>,
    orientation:Option<EncodedOrientationCursor>,
    paging:Option<RasterPagingJob>,
    canceled:bool,
}

impl<const N:usize> PagedWebpDecodeJob<N>{
    /// 📏️ Quotes the signature check and both owner placements before taking any source.
    pub fn admission_demand(source:&PagedBytes<N>,max_pixels:usize,max_bytes:usize)->Result<(RetirementDemand,u64),ValueError>{
        let (mut demand,work,_)=Decoder::<N>::paged_input_quote(source,max_pixels.min(MAX_IMAGE_PIXELS),max_bytes).map_err(codec_error)?;
        let placement=Self::owner_placement();
        demand.copy_bytes+=placement;
        Ok((demand,work+placement as u64))
    }

    /// 📥️ Starts the paged WebP job and returns the donor untouched on denial.
    pub fn admit(source:&mut ControlledRetirement<PagedBytes<N>>,max_pixels:usize,max_bytes:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        if !source.original_is_untouched(){return Err(codec_error(DecodeError::Incomplete))}
        let (demand,work)=Self::admission_demand(source.original().ok_or_else(||codec_error(DecodeError::Incomplete))?,max_pixels,max_bytes)?;
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
        let placement=Self::owner_placement();
        if !effect.performed(placement as u64)?{return Ok(None)}
        let mut grant=effect.grant();
        grant.maximum_copy_bytes-=placement;
        let Some((decoder,mut receipt))=Decoder::admit_paged(source,max_pixels.min(MAX_IMAGE_PIXELS),max_bytes,&mut effect.nested(grant)).map_err(codec_error)? else{return Ok(None)};
        receipt.copied_bytes+=placement;
        Ok(Some((Self{decoder,pending:None,orientation:None,paging:None,canceled:false},receipt)))
    }

    /// 📏️ Quotes the next decode, owner transfer, reservation or page copy.
    pub fn next_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.canceled{return Err(codec_error(DecodeError::Cancelled))}
        if let Some(paging)=&self.paging{return paging.next_demand()}
        if let Some((_,bytes))=self.orientation.as_ref().and_then(EncodedOrientationCursor::next_read){
            let copy_bytes=size_of::<EncodedOrientationCursor>()+EncodedOrientationCursor::MAXIMUM_READ_BYTES;
            return Ok((RetirementDemand{copy_bytes,depth:self.decoder.source_depth,..Default::default()},copy_bytes as u64+(bytes as u64)*self.decoder.source_work));
        }
        if self.pending.is_some(){
            let (mut demand,work)=RasterPagingJob::admission_demand();
            demand.copy_bytes+=PAGING_PLACEMENT;
            return Ok((demand,work+PAGING_PLACEMENT as u64))
        }
        if self.decoder.progress().done{
            return Ok((RetirementDemand{copy_bytes:size_of::<RasterImage>()+RASTER_PLACEMENT,depth:1,..Default::default()},1+RASTER_PLACEMENT as u64))
        }
        Ok((RetirementDemand{
            copy_bytes:self.decoder.next_copy_byte_demand(),
            capacity_bytes:self.decoder.next_capacity_byte_demand(),
            depth:self.decoder.next_depth_demand(),
            ..Default::default()
        },self.decoder.next_work_unit_demand()))
    }

    /// ▶️ Advances one funded stage without returning partially decoded pixels.
    pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        let (demand,work)=self.next_demand()?;
        let mut grant=effect.grant();
        if grant.maximum_items==0||!retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<work{return Ok(Default::default())}
        if let Some(paging)=self.paging.as_mut(){return paging.advance(effect)}
        if let Some((cursor,(offset,length)))=self.orientation.as_mut().and_then(|cursor|cursor.next_read().map(|read|(cursor,read))){
            if !effect.performed(work)?{return Ok(Default::default())}
            let mut buffer=[0;EncodedOrientationCursor::MAXIMUM_READ_BYTES];
            let end=self.decoder.exif.map_or(0,|(_,end)|end);
            let copied=if offset.checked_add(length).is_some_and(|read_end|read_end<=end){
                self.decoder.source.read_bytes(offset,&mut buffer[..length])
            }else{0};
            cursor.supply(&buffer[..copied],end);
            return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
        }
        if self.pending.is_some(){
            if !effect.performed(PAGING_PLACEMENT as u64)?{return Ok(Default::default())}
            grant.maximum_copy_bytes-=PAGING_PLACEMENT;
            let orientation=self.orientation.as_ref().and_then(EncodedOrientationCursor::result).unwrap_or_default();
            let Some((paging,mut receipt))=RasterPagingJob::admit_oriented(&mut self.pending,orientation,&mut effect.nested(grant))? else{return Ok(Default::default())};
            receipt.copied_bytes+=PAGING_PLACEMENT;
            self.paging=Some(paging);
            return Ok(receipt)
        }
        if self.decoder.progress().done{
            if !effect.performed(RASTER_PLACEMENT as u64)?{return Ok(Default::default())}
            grant.maximum_copy_bytes-=RASTER_PLACEMENT;
            let Some((image,mut receipt))=self.decoder.take_result(&mut effect.nested(grant)).map_err(codec_error)? else{return Ok(Default::default())};
            receipt.copied_bytes+=RASTER_PLACEMENT;
            self.pending=Some(image);
            self.orientation=self.decoder.exif.map(|(start,end)|EncodedOrientationCursor::from_tiff_range(start,end));
            return Ok(receipt)
        }
        grant.maximum_items=1;
        self.decoder.advance(&mut effect.nested(grant)).map(|(_,receipt)|receipt).map_err(codec_error)
    }

    /// 📊️ Reports codec progress and the separately bounded page copy when it has started.
    pub fn progress(&self)->(DecodeProgress,Option<PixelProgress>){
        (self.decoder.progress(),self.paging.as_ref().map(RasterPagingJob::progress))
    }

    /// ✅️ Whether one complete paged raster is ready to transfer.
    pub fn result_available(&self)->bool{
        !self.canceled&&self.paging.as_ref().is_some_and(RasterPagingJob::result_available)
    }

    /// 📏️ Quotes the last owner transfer after the output is ready.
    pub fn result_demand()->(RetirementDemand,u64){RasterPagingJob::result_demand()}

    /// 📤️ Transfers a complete paged result. The enclosing work still owns the original and scratch.
    pub fn take_result(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PagedRaster,RetainedCloneProgress)>,ValueError>{
        if self.canceled{return Err(codec_error(DecodeError::Cancelled))}
        self.paging.as_mut().ok_or_else(||codec_error(DecodeError::Incomplete))?.take_result(effect)
    }

    /// ⏹️ Stops decode and conversion without dropping owned buffers.
    pub fn cancel(&mut self){self.canceled=true;self.decoder.cancel();}

    fn owner_placement()->usize{size_of::<Option<Self>>().saturating_sub(size_of::<Option<Decoder<N>>>())}
}

fn codec_error(error:DecodeError)->ValueError{
    let (kind,message)=match error{
        DecodeError::Invalid(message)|DecodeError::Unsupported(message)=>(ValueRefusalKind::InvalidValue,message),
        DecodeError::Incomplete=>(ValueRefusalKind::InvariantViolated,"WebP result is incomplete. | WebP-Ergebnis ist unvollständig."),
        DecodeError::Cancelled=>(ValueRefusalKind::Canceled,"WebP decoding was cancelled. | WebP-Dekodierung wurde abgebrochen."),
        DecodeError::WorkLimit=>(ValueRefusalKind::WorkLimit,"WebP decoding exceeded its work limit. | WebP-Dekodierung hat ihr Arbeitslimit überschritten."),
        DecodeError::AllocationFailed=>(ValueRefusalKind::AllocationFailed,"WebP could not allocate its image. | WebP konnte keinen Bildspeicher zuweisen."),
    };
    ValueError::literal(kind,message)
}
