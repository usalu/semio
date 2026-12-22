//! 📥️ Budgeted PNG uploads of surface paint: a queue of resumable scanline decodes that a frame advances in slices instead of decoding on the host call. See [`super`].

use super::*;
use semio_framework_pixels::{editing::PixelProgress,PngScanlineDecoder,PngScanlineStep,RasterImage as PixelImage};
use std::collections::VecDeque;

// #region 🔖️Upload
/// 🧮️ One unit is one compressed or inflated byte; a finished scanline is charged twice its raw bytes.
pub(super) const FRAME_UPLOAD_UNITS:usize=65536;
/// 🎞️ The slice a scene build advances itself.
pub(super) const SCENE_UPLOAD_UNITS:usize=32768;

/// 🧵️ One queued decode and every key that receives its image.
struct PendingUpload {keys:Vec<String>,decoder:PngScanlineDecoder,image:PixelImage,rows:u32}

#[derive(Default)]
pub(super) struct UploadQueue {pending:VecDeque<PendingUpload>,generation:u64}

impl UploadQueue {
    fn changed(&mut self){self.generation=self.generation.checked_add(1).expect("upload generation exhausted");}
    pub fn is_empty(&self)->bool{self.pending.is_empty()}
    pub fn contains(&self,key:&str)->bool{self.pending.iter().any(|upload|upload.keys.iter().any(|held|held==key))}
    /// ✂️ Takes `key` out of the queue; a decode that no other key waits for is dropped.
    pub fn remove(&mut self,key:&str){
        if !self.contains(key){return;}
        for upload in &mut self.pending{upload.keys.retain(|held|held!=key);}
        self.pending.retain(|upload|!upload.keys.is_empty());
        self.changed();
    }
    /// 🫂️ Lets `key` receive the image still being decoded for `source`; answers `false` when nothing is queued for it.
    pub fn follow(&mut self,source:&str,key:&str)->bool{
        if !self.contains(source){return false;}
        if source!=key{
            self.remove(key);
            if let Some(upload)=self.pending.iter_mut().find(|upload|upload.keys.iter().any(|held|held==source)){upload.keys.push(key.to_owned());self.changed();}
        }
        true
    }
    pub fn cancel(&mut self){if !self.pending.is_empty(){self.pending.clear();self.changed();}}
    pub fn close_step(&mut self)->bool{if self.pending.pop_front().is_some(){self.changed();false}else{true}}
    pub fn begin(&mut self,key:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{
        if bytes.len()>67108864{return Err(semio_framework_pixels::RasterError::Codec("PNG byte limit exceeded".into()).into());}
        let decoder=PngScanlineDecoder::new(bytes)?;
        let (width,height)=(decoder.width(),decoder.height());
        let extent=(width as usize).checked_mul(height as usize).filter(|pixels|*pixels<=16777216).and_then(|pixels|pixels.checked_mul(4)).ok_or_else(||semio_framework_pixels::RasterError::Codec("PNG pixel limit exceeded".into()))?;
        self.remove(key);
        self.pending.push_back(PendingUpload {keys:vec![key.to_owned()],decoder,image:PixelImage {width,height,pixels:Vec::with_capacity(extent)},rows:0});
        self.changed();
        Ok(())
    }
    pub fn progress(&self)->PixelProgress{
        let (completed,total)=self.pending.iter().fold((0,0),|(completed,total),upload|(completed+upload.rows as usize,total+upload.image.height as usize));
        PixelProgress {completed,total,done:self.pending.is_empty()}
    }
    /// ⏭️ Decodes the front upload for at most `units`; a failed upload is dropped and leaves every installed image untouched.
    pub fn advance(&mut self,units:usize)->Result<Option<(Vec<String>,PixelImage)>,FrameworkSurfacePaintError>{
        let Some(upload)=self.pending.front_mut() else{return Ok(None)};
        let row_units=upload.image.width as usize*8+2;let mut left=units;
        let result:Result<bool,semio_framework_pixels::RasterError>=(||{while left>0{match upload.decoder.step(left)?{
            PngScanlineStep::Pending=>return Ok(false),
            PngScanlineStep::Row(row)=>{upload.image.pixels.extend_from_slice(&row);upload.rows+=1;left=left.saturating_sub(row_units);}
            PngScanlineStep::Done=>return Ok(true),
        }}Ok(false)})();
        match result{
            Ok(true)=>{let upload=self.pending.pop_front().ok_or_else(||semio_framework_pixels::RasterError::Codec("PNG upload lost".into()))?;self.changed();
                if upload.image.pixels.len()!=upload.image.width as usize*upload.image.height as usize*4{return Err(semio_framework_pixels::RasterError::Codec("PNG decoded extent mismatch".into()).into());}
                Ok(Some((upload.keys,upload.image)))}
            Ok(false)=>Ok(None),
            Err(error)=>{self.pending.pop_front();self.changed();Err(error.into())}
        }
    }
}

impl RasterHost {
    /// 📥️ Queues a PNG for budgeted decoding under `key`, refusing a malformed header at once; a pending upload of the same key is replaced.
    pub fn begin_upload_image_key(&mut self,key:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.upload_error=None;self.uploads.begin(key,bytes)}
    pub fn begin_upload_layer_image(&mut self,layer_id:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.begin_upload_image_key(&Self::layer_pixel_buffer_key(layer_id),bytes)}
    pub fn uploads_pending(&self)->bool{!self.uploads.is_empty()}
    /// 🔢️ Identifies admissions, replacements and removals in the upload queue.
    pub fn upload_generation(&self)->u64{self.uploads.generation}
    /// 🛑️ Drops every queued upload; the installed images stay as they are.
    pub fn cancel_uploads(&mut self){self.uploads.cancel();}
    pub fn upload_progress_json(&self)->String{let progress=self.uploads.progress();serde_json::json!({"pending":!progress.done,"completed":progress.completed,"total":progress.total,"error":self.upload_error}).to_string()}
    fn advance_uploads_typed(&mut self,units:usize)->Result<PixelProgress,FrameworkSurfacePaintError>{
        match self.uploads.advance(units){
            Ok(Some((keys,image)))=>self.install_image(keys,image),
            Ok(None)=>{}
            Err(error)=>{self.upload_error=Some(error.to_string());return Err(error);}
        }
        Ok(self.uploads.progress())
    }
    pub fn advance_uploads(&mut self,units:usize)->Result<PixelProgress,String>{
        if !(1..=1048576).contains(&units){return Err("Upload grant must be between 1 and 1048576".into());}
        self.advance_uploads_typed(units.min(FRAME_UPLOAD_UNITS)).map_err(|error|error.to_string())
    }
    pub(super) fn advance_scene_work(&mut self){
        let _=self.advance_uploads_typed(SCENE_UPLOAD_UNITS);
        if self.uploads.is_empty(){let _=self.advance_retained(compositing::SCENE_COMPOSITE_STEPS);}
    }
    pub(super) fn install_image(&mut self,keys:Vec<String>,decoded:PixelImage){
        let image=keys.iter().filter_map(|key|self.buffers.paint.get(key)).find(|current|current.width==decoded.width&&current.height==decoded.height&&current.pixels==decoded.pixels).cloned().unwrap_or_else(||Arc::new(decoded));
        let mut changed=false;
        for key in keys{
            if self.buffers.paint.get(&key).is_some_and(|current|current.width==image.width&&current.height==image.height&&current.pixels==image.pixels){continue;}
            self.buffers.paint.insert(key,Arc::clone(&image));
            changed=true;
        }
        if changed{self.images_changed();}
    }
    /// 🤲️ Whether `key` holds its latest image: installed and not waiting for a newer decode.
    pub fn holds_image_key(&self,key:&str)->bool{self.buffers.paint.contains_key(key)&&!self.uploads.contains(key)}
    /// 🪞️ Gives `key` the image of `source` without decoding it again, installed or still queued; answers `false` when `source` has neither.
    pub fn share_image_key(&mut self,source:&str,key:&str)->bool{
        if self.uploads.follow(source,key){return true;}
        let Some(image)=self.buffers.paint.get(source).cloned() else{return false};
        self.uploads.remove(key);
        if self.buffers.paint.get(key).is_none_or(|current|!Arc::ptr_eq(current,&image)){self.buffers.paint.insert(key.to_owned(),image);self.images_changed();}
        true
    }
    /// 🗑️ Releases the image of a key the document no longer names, with any decode still queued for it.
    pub fn release_image_key(&mut self,key:&str){
        self.uploads.remove(key);
        if self.buffers.paint.remove(key).is_some(){self.images_changed();}
    }
    fn images_changed(&mut self){
        self.refresh_image_extents();
        self.invalidate_paint_gesture();
        self.invalidate_composite();
    }
    fn drain_uploads(&mut self)->Result<(),FrameworkSurfacePaintError>{
        while !self.uploads.is_empty(){self.advance_uploads_typed(usize::MAX)?;}
        Ok(())
    }
    /// 🧊️ Cold synchronous upload for callers that cannot yield: queues, then drains the queue to its end.
    pub fn upload_raster_image_key(&mut self,key:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.begin_upload_image_key(key,bytes)?;self.drain_uploads()}
    pub fn upload_layer_image(&mut self,layer_id:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.begin_upload_layer_image(layer_id,bytes)?;self.drain_uploads()}
}
// #endregion 🔖️Upload
