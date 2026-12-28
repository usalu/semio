//! 🖼️ One PDF image as straight RGBA, converted a bounded number of pixels at a time; twin of `🟦️.ts`.
use semio_framework_pixels::{jpeg_decoding::{JpegDecodeInput,JpegDecodeJob,MAXIMUM_JPEG_WORKING_BYTES},BlockingTurns,EffectTurns,Orientation};
use semio_s_artifact_draw_drawing_model::picture_pixels::{probe,AdmissionJob};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use crate::deserializers::artifacts::pdf::v1_7::any::document::paint::{components,rgb_within};
use crate::deserializers::artifacts::pdf::v1_7::any::document::program::{PdfRaster,PdfResources,PdfSpace};
use crate::deserializers::artifacts::pdf::v1_7::any::document::report::PdfDroppedKind;

const JPEG_ITEMS:usize=4096;
const JPEG_ENCODED_BYTES:usize=67_108_864;
/// ⛽️ Function nodes one image may evaluate over all its distinct colours.
const IMAGE_COLOUR_WORK:usize=1<<24;

fn samples_fit(raster:&PdfRaster,channels:usize,bits:u32)->bool {
    matches!(bits,1|2|4|8|16) && (raster.width as usize).checked_mul(channels*bits as usize).map(|row|row.div_ceil(8)).and_then(|row|row.checked_mul(raster.height as usize)).is_some_and(|length|raster.data.len()>=length)
}
fn space_of(raster:&PdfRaster)->PdfSpace {
    if raster.image_mask {return PdfSpace {family:"gray".into(),..Default::default()};}
    raster.color_space.clone().unwrap_or_else(||PdfSpace {family:"gray".into(),..Default::default()})
}
fn depth_of(raster:&PdfRaster)->u32 {if raster.image_mask {1} else {raster.bits}}
fn sample(raster:&PdfRaster,channels:usize,x:usize,y:usize,channel:usize)->u32 {
    let bits=depth_of(raster) as usize;
    let row=(raster.width as usize*channels*bits).div_ceil(8);
    let bit=(x*channels+channel)*bits;
    let at=y*row+bit/8;
    match bits {
        16=>u32::from(raster.data[at])<<8|u32::from(raster.data[at+1]),
        8=>u32::from(raster.data[at]),
        _=>u32::from(raster.data[at]>>(8-bit%8-bits))&((1<<bits)-1),
    }
}
fn decode_range(raster:&PdfRaster,space:&PdfSpace,channel:usize)->[f64;2] {
    if raster.decode.len()>=2*(channel+1) {return [raster.decode[2*channel],raster.decode[2*channel+1]];}
    match (space.family.as_str(),channel) {
        ("indexed",_)=>[0.0,f64::from((1u32<<depth_of(raster).min(16))-1)],
        ("lab",0)=>[0.0,100.0],
        ("lab",_)=>[space.range.get(2*channel-2).copied().unwrap_or(-100.0),space.range.get(2*channel-1).copied().unwrap_or(100.0)],
        _=>[0.0,1.0],
    }
}
fn value(raster:&PdfRaster,space:&PdfSpace,raw:u32,channel:usize)->f64 {
    let [low,high]=decode_range(raster,space,channel);
    low+f64::from(raw)*(high-low)/f64::from((1u32<<depth_of(raster).min(16))-1)
}
fn byte(value:f64)->u8 {(value.clamp(0.0,1.0)*255.0).round() as u8}

/// 🔍️ Why an image cannot be converted, decided before any pixel is read.
pub fn admit_raster(raster:&PdfRaster,remaining_pixels:u64)->Result<(),PdfDroppedKind> {
    let pixels=u64::from(raster.width).saturating_mul(u64::from(raster.height));
    if pixels==0 {return Err(PdfDroppedKind::ImageInvalid);}
    if pixels>remaining_pixels {return Err(PdfDroppedKind::ImageLimit);}
    match raster.encoding.as_str() {
        ""=>{
            let space=space_of(raster);
            let channels=components(&space);
            if channels==0 || space.family=="pattern" {return Err(PdfDroppedKind::ColourSpace);}
            if !samples_fit(raster,channels,depth_of(raster)) {return Err(PdfDroppedKind::ImageInvalid);}
            Ok(())
        }
        "jpeg" if !raster.image_mask && raster.data.len()<=JPEG_ENCODED_BYTES=>Ok(()),
        _=>Err(PdfDroppedKind::ImageCodec),
    }
}

/// 📷️ The admission of the embedded JPEG itself, where the image draws it unchanged: no mask, colour key, inverted decode, turn or other extent.
pub fn original_jpeg(raster:&PdfRaster)->Option<AdmissionJob> {
    let plain=raster.encoding=="jpeg"&&!raster.image_mask&&raster.soft_mask.is_none()&&raster.mask.is_none()&&raster.color_key.is_empty()&&raster.decode.first()!=Some(&1.0);
    let info=plain.then(||probe(&raster.data).ok()).flatten()?;
    (info.orientation==Orientation::NoTransforms&&[info.width,info.height]==[raster.width,raster.height]).then(||AdmissionJob::new(raster.data.clone()).ok()).flatten()
}

/// ⏳️ The conversion of one admitted image, resumable between pixels.
pub struct RasterConversion {pub name:String,stencil:[u8;3],jpeg:Option<Box<JpegDecodeJob>>,decoded:Vec<u8>,pub pixels:Vec<[u8;4]>,memo:Option<(Vec<u32>,[u8;3])>,work:usize}

impl RasterConversion {
    pub fn new(name:String,raster:&PdfRaster,stencil:[u8;3])->Result<Self,PdfDroppedKind> {
        let jpeg=if raster.encoding=="jpeg" {
            let input=JpegDecodeInput {data:raster.data.clone(),max_pixels:(raster.width as usize)*(raster.height as usize),max_bytes:JPEG_ENCODED_BYTES,max_segments:65_536,max_working_bytes:MAXIMUM_JPEG_WORKING_BYTES};
            Some(Box::new(JpegDecodeJob::new(input).map_err(|_|PdfDroppedKind::ImageInvalid)?))
        } else {None};
        Ok(Self {name,stencil,jpeg,decoded:Vec::new(),pixels:Vec::new(),memo:None,work:IMAGE_COLOUR_WORK})
    }

    fn decode_turn(&mut self)->Result<bool,PdfDroppedKind> {
        let Some(job)=self.jpeg.as_mut() else {return Ok(true);};
        let grant=RetainedCloneGrant {maximum_items:JPEG_ITEMS,maximum_copy_bytes:job.next_copy_byte_demand().max(32).saturating_mul(JPEG_ITEMS),maximum_capacity_bytes:job.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:job.next_depth_demand()};
        let mut turns=BlockingTurns::new(1<<40);
        let (progress,_)=turns.turn(grant,|effect|job.advance(effect)).ok().and_then(Result::ok).ok_or(PdfDroppedKind::ImageInvalid)?;
        if progress.done {
            let image=job.result().map_err(|_|PdfDroppedKind::ImageInvalid)?;
            self.decoded=image.pixels.clone();
            self.jpeg=None;
        }
        Ok(progress.done)
    }

    fn colour(&mut self,raster:&PdfRaster,space:&PdfSpace,raw:Vec<u32>)->[u8;3] {
        if let Some((key,colour))=&self.memo {if *key==raw {return *colour;}}
        let values=raw.iter().enumerate().map(|(channel,raw)|value(raster,space,*raw,channel)).collect::<Vec<_>>();
        let colour=rgb_within(space,&values,&mut self.work).map_or([0,0,0],|colour|colour.map(byte));
        self.memo=Some((raw,colour));
        colour
    }

    fn alpha(raster:&PdfRaster,resources:&PdfResources,x:usize,y:usize)->u8 {
        let soft=raster.soft_mask.as_ref().map(|name|(name,false)).or_else(||raster.mask.as_ref().map(|name|(name,true)));
        let Some((name,stencil))=soft else {return 255;};
        let Some(mask)=resources.images.get(name) else {return 255;};
        let space=PdfSpace {family:"gray".into(),..Default::default()};
        if !mask.encoding.is_empty() || mask.width==0 || mask.height==0 || !samples_fit(mask,1,depth_of(mask)) {return 255;}
        let at=|position:usize,from:u32,to:u32|((position as u64*u64::from(to))/u64::from(from)) as usize;
        let level=value(mask,&space,sample(mask,1,at(x,raster.width,mask.width),at(y,raster.height,mask.height),0),0);
        if stencil {if level<0.5 {255} else {0}} else {byte(level)}
    }

    /// ⏭️ Converts at most `budget` pixels; `true` once every pixel is there.
    pub fn advance(&mut self,resources:&PdfResources,budget:usize)->Result<bool,PdfDroppedKind> {
        let raster=resources.images.get(&self.name).ok_or(PdfDroppedKind::MissingResource)?;
        if !self.decode_turn()? {return Ok(false);}
        let (width,total)=(raster.width as usize,(raster.width as usize)*(raster.height as usize));
        let space=space_of(raster);
        let channels=components(&space);
        if raster.encoding=="jpeg" && self.decoded.len()<total*4 {return Err(PdfDroppedKind::ImageInvalid);}
        let inverted=raster.decode.first()==Some(&1.0) && raster.decode.get(1)==Some(&0.0);
        for index in self.pixels.len()..total.min(self.pixels.len().saturating_add(budget)) {
            let (x,y)=(index%width,index/width);
            let pixel=if raster.encoding=="jpeg" {
                let mut colour=[self.decoded[4*index],self.decoded[4*index+1],self.decoded[4*index+2]];
                if inverted {colour=colour.map(|channel|255-channel);}
                [colour[0],colour[1],colour[2],Self::alpha(raster,resources,x,y)]
            } else if raster.image_mask {
                if value(raster,&space,sample(raster,1,x,y,0),0)<0.5 {[self.stencil[0],self.stencil[1],self.stencil[2],255]} else {[0,0,0,0]}
            } else {
                let raw=(0..channels).map(|channel|sample(raster,channels,x,y,channel)).collect::<Vec<_>>();
                let keyed=raster.color_key.len()>=2*channels && raw.iter().enumerate().all(|(channel,raw)|(raster.color_key[2*channel]..=raster.color_key[2*channel+1]).contains(raw));
                let colour=self.colour(raster,&space,raw);
                if self.work==0 {return Err(PdfDroppedKind::ColourFunction);}
                [colour[0],colour[1],colour[2],if keyed {0} else {Self::alpha(raster,resources,x,y)}]
            };
            self.pixels.push(pixel);
        }
        Ok(self.pixels.len()==total)
    }
}
