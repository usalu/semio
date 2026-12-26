//! 📥️ Budgeted PNG uploads of surface paint: a queue of resumable scanline decodes that a frame advances in slices instead of decoding on the host call. See [`super`].

use super::*;
use semio_framework_pixels::{editing::PixelProgress,PngScanlineDecoder,PngScanlineStep,RasterImage as PixelImage};

pub(super) use semio_framework_surface_paint_model::{UploadQueue, FRAME_UPLOAD_UNITS, SCENE_UPLOAD_UNITS};

impl RasterHost {
    /// 📥️ Queues a PNG for budgeted decoding under `key`, refusing a malformed header at once; a pending upload of the same
    /// key that has not begun is replaced, the one being decoded still arrives first.
    pub fn begin_upload_image_key(&mut self,key:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.upload_error=None;self.uploads.begin(key,None,bytes)}
    /// 🏷️ [`RasterHost::begin_upload_image_key`] for bytes a publication names `name`.
    pub fn begin_upload_named_image_key(&mut self,key:&str,name:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.upload_error=None;self.uploads.begin(key,Some(name.to_owned()),bytes)}
    pub fn begin_upload_layer_image(&mut self,layer_id:&str,bytes:&[u8])->Result<(),FrameworkSurfacePaintError>{self.begin_upload_image_key(&Self::layer_pixel_buffer_key(layer_id),bytes)}
    pub fn uploads_pending(&self)->bool{!self.uploads.is_empty()}
    /// 🩶️ Gives `key` a flat picture of `width`×`height` until its own arrives, and answers that picture's identity.
    pub fn show_placeholder_key(&mut self,key:&str,width:u32,height:u32,rgba:[u8;4])->Option<usize>{
        let pixels=(width as usize).checked_mul(height as usize).filter(|pixels|(1..=16777216).contains(pixels))?;
        self.set_picture(key,Arc::new(PixelImage {width,height,pixels:rgba.repeat(pixels)}));
        self.settle_held();
        self.images_changed();
        self.image_key_identity(key)
    }
    /// 🪪️ Names the picture `key` shows now; it changes exactly when another picture is installed.
    pub fn image_key_identity(&self,key:&str)->Option<usize>{self.picture_of(key).map(|image|Arc::as_ptr(image) as usize)}
    /// 🔢️ Identifies admissions, replacements and removals in the upload queue.
    pub fn upload_generation(&self)->u64{self.uploads.generation()}
    /// 🛑️ Drops every queued upload; the installed images stay as they are.
    pub fn cancel_uploads(&mut self){self.uploads.cancel();}
    pub fn upload_progress_json(&self)->String{let progress=self.uploads.progress();serde_json::json!({"pending":!progress.done,"completed":progress.completed,"total":progress.total,"error":self.upload_error}).to_string()}
    fn advance_uploads_typed(&mut self,units:usize)->Result<PixelProgress,FrameworkSurfacePaintError>{
        match self.uploads.advance(units){
            Ok(Some((keys,tag,image)))=>self.install_image(keys,tag,image),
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
    pub(super) fn install_image(&mut self,keys:Vec<String>,tag:Option<String>,decoded:PixelImage){
        let image=keys.iter().filter_map(|key|self.picture_of(key)).find(|current|current.width==decoded.width&&current.height==decoded.height&&current.pixels==decoded.pixels).cloned().unwrap_or_else(||Arc::new(decoded));
        let mut changed=false;
        for key in keys{
            if !self.picture_of(&key).is_some_and(|current|current.width==image.width&&current.height==image.height&&current.pixels==image.pixels){
                self.set_picture(&key,Arc::clone(&image));
                changed=true;
            }
            self.tag_picture(&key,tag.clone());
        }
        self.settle_held();
        if changed{self.images_changed();}
    }
    /// 🤲️ Whether `key` holds its latest image: installed and not waiting for a newer decode.
    pub fn holds_image_key(&self,key:&str)->bool{self.buffers.paint.contains_key(key)&&!self.uploads.contains(key)}
    /// 🪞️ Gives `key` the image of `source` without decoding it again: the installed one at once and, while `source` still
    /// decodes another, that one when it is done. Answers `false` when `source` has neither.
    pub fn share_image_key(&mut self,source:&str,key:&str)->bool{
        let queued=self.uploads.follow(source,key);
        if self.picture_of(source).is_none(){return queued;}
        if !queued{self.uploads.remove(key);}
        if self.share_picture(source,key){self.settle_held();self.images_changed();}
        true
    }
    /// 🗑️ Releases the image of a key the document no longer names, with any decode still queued for it.
    pub fn release_image_key(&mut self,key:&str){
        self.uploads.remove(key);
        if self.forget_picture(key){self.images_changed();}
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
