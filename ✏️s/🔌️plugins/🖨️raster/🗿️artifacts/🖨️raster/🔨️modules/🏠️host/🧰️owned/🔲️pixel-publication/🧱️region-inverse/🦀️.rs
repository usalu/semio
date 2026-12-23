//! 🧱️ The sparse inverse of a repaint: one `write-pixel-region` holding the old samples of the changed pixels alone, instead of the whole replaced image.
use super::*;
use semio_s_artifact_raster_raster_model::SemioImageSnapshot;

/// 🪪️ Whether `child` was minted from its own content under `key`, so writing the old samples back files the very same asset again.
fn content_keyed(key:&str,child:&RasterAssetChild)->bool{
    let Some(digest)=key.strip_prefix("image-").filter(|digest|digest.len()==16)else{return false};
    child.child_id.strip_prefix("raster-asset-")==Some(digest)&&child.target.artifact_id.strip_suffix("-image")==Some(key)
}

/// 🔭️ The `[left, top, right, bottom]` outside which `operation` cannot have changed an image of this extent. A mask is read
/// as coverage before it is painted, so any of its pixels may differ.
fn search_window(operation:&RasterMutation,mask:bool,width:u32,height:u32)->[u32;4]{
    let whole=[0,0,width,height];
    if mask{return whole;}
    match operation{
        RasterMutation::WritePixelRegion(value)=>[value.x.min(width),value.y.min(height),value.x.saturating_add(value.width).min(width),value.y.saturating_add(value.height).min(height)],
        RasterMutation::PaintStroke(value)=>{
            let mut window:Option<[u32;4]>=None;
            let mut from=value.points.first().map(|point|[point.x,point.y]);
            for point in &value.points{
                let to=[point.x,point.y];
                if let Some(rect)=stroke_bounds(&[from.unwrap_or(to),to],value.brush.size,width,height){
                    let next=[rect.x,rect.y,rect.x+rect.width,rect.y+rect.height];
                    window=Some(window.map_or(next,|seen|[seen[0].min(next[0]),seen[1].min(next[1]),seen[2].max(next[2]),seen[3].max(next[3])]));
                }
                from=Some(to);
            }
            window.unwrap_or(whole)
        },
        _=>whole,
    }
}

impl RasterPixelMutationWork{
    fn old_image(&self,base:&RasterSnapshot)->Result<std::sync::Arc<SemioImageSnapshot>,&'static str>{
        let previous=self.data()?.previous.as_deref().ok_or("raster-store.pixel-previous")?;
        base.assets.get(previous).and_then(|child|child.local_owner::<SemioImageSnapshot>()).ok_or("raster-store.pixel-inverse-source")
    }

    /// 🚦️ The search window when this repaint replaces an image nothing else shows with one of the same extent, so its old
    /// samples alone restore it exactly; `None` keeps the whole-image inverse (a first image, a reshape, a shared or
    /// reused destination, an image not filed under its content).
    pub(super) fn region_window(&self,base:&RasterSnapshot,operation:&RasterMutation)->Option<[u32;4]>{
        let data=self.data().ok()?;
        let result=data.result.as_ref()?;
        if !self.release||result.reuse_destination||matches!(operation,RasterMutation::TransformImage(_)){return None;}
        let previous=data.previous.as_deref()?;
        let child=base.assets.get(previous)?;
        if !content_keyed(previous,child){return None;}
        let old=child.local_owner::<SemioImageSnapshot>()?;
        let new=data.payload.as_ref()?.image();
        if old.width!=new.width||old.height!=new.height||old.frames.first()?.rgba8.len()!=new.frames.first()?.rgba8.len(){return None;}
        Some(search_window(operation,data.mask.is_some(),old.width,old.height))
    }

    fn window_area(&self)->usize{(self.window[2]-self.window[0])as usize*(self.window[3]-self.window[1])as usize}

    /// 📏️ The pixels the next scan step compares: the rest of the current window row, within `body` bytes.
    pub(super) fn scan_pixels(&self,body:usize)->usize{
        if self.cursor>=self.window_area(){return 0;}
        let columns=(self.window[2]-self.window[0])as usize;
        (columns-self.cursor%columns).min((body.min(32768)/4).max(1))
    }

    /// 🔎️ Narrows the window to the smallest rectangle holding every pixel the repaint changed and counts those pixels and
    /// their runs, one row segment per step.
    pub(super) fn step_scan(&mut self,base:&RasterSnapshot,cx:&mut dyn RasterWork)->Result<(),&'static str>{
        if self.cursor>=self.window_area(){self.phase=if self.bounds.is_some(){Phase::ReserveSamples}else{Phase::Detach};return Ok(());}
        let pixels=self.scan_pixels(cx.retained_grant().maximum_copy_bytes);
        if !Self::admit(cx,pixels*4,0){return Ok(());}
        let old=self.old_image(base)?;
        let new=self.data()?.payload.as_ref().ok_or("raster-store.pixel-payload")?.image();
        let columns=(self.window[2]-self.window[0])as usize;
        let(x,y)=(self.window[0]as usize+self.cursor%columns,self.window[1]as usize+self.cursor/columns);
        let at=(y*old.width as usize+x)*4;
        let before=&old.frames[0].rgba8[at..at+pixels*4];
        let after=&new.frames[0].rgba8[at..at+pixels*4];
        if before!=after{
            let(mut first,mut last,mut inside,mut changed,mut starts)=(None,0,false,0,0);
            for(offset,(left,right))in before.chunks_exact(4).zip(after.chunks_exact(4)).enumerate(){
                let differs=left!=right;
                if differs{first.get_or_insert(offset);last=offset;changed+=1;starts+=usize::from(!inside);}
                inside=differs;
            }
            let first=first.ok_or("raster-store.pixel-inverse-scan")?;
            self.changed+=changed;
            self.starts+=starts;
            let next=[(x+first)as u32,y as u32,(x+last+1)as u32,y as u32+1];
            self.bounds=Some(self.bounds.map_or(next,|seen|[seen[0].min(next[0]),seen[1].min(next[1]),seen[2].max(next[2]),seen[3].max(next[3])]));
        }
        self.cursor+=pixels;
        Self::receipt(cx,pixels*4,0)
    }

    fn bounds_area(&self)->usize{self.bounds.map_or(0,|bounds|(bounds[2]-bounds[0])as usize*(bounds[3]-bounds[1])as usize)}

    /// 📏️ The bytes the changed pixels' old samples and, unless the whole rectangle changed, their runs need.
    pub(super) fn sample_bytes(&self)->usize{self.changed*4+self.run_bytes()}

    fn run_bytes(&self)->usize{if self.changed==self.bounds_area(){0}else{self.starts*8}}

    pub(super) fn step_reserve_samples(&mut self,cx:&mut dyn RasterWork)->Result<(),&'static str>{
        let bytes=self.sample_bytes();
        if !Self::admit(cx,0,bytes){return Ok(());}
        let(samples,runs)=(self.changed*4,self.run_bytes());
        let data=self.owned.as_mut().ok_or("raster-store.pixel-publication-owner")?;
        data.samples.try_reserve_exact(samples).map_err(|_|"raster-store.pixel-inverse-samples-reservation")?;
        data.runs.try_reserve_exact(runs).map_err(|_|"raster-store.pixel-inverse-runs-reservation")?;
        let capacity=data.samples.capacity()+data.runs.capacity();
        self.cursor=0;
        self.phase=Phase::Samples;
        Self::receipt(cx,0,capacity)
    }

    /// 📏️ The pixels the next collect step reads: the rest of the current rectangle row, within `body` bytes.
    pub(super) fn sample_pixels(&self,body:usize)->usize{
        if self.cursor>=self.bounds_area(){return 0;}
        let columns=self.bounds.map_or(1,|bounds|(bounds[2]-bounds[0])as usize);
        (columns-self.cursor%columns).min((body.min(32768)/4).max(1))
    }

    /// 🧺️ Keeps the old samples of the changed pixels and, for a partly changed rectangle, where they lie.
    pub(super) fn step_samples(&mut self,base:&RasterSnapshot,cx:&mut dyn RasterWork)->Result<(),&'static str>{
        if self.cursor>=self.bounds_area(){self.phase=Phase::Region;return Ok(());}
        let pixels=self.sample_pixels(cx.retained_grant().maximum_copy_bytes);
        if !Self::admit(cx,pixels*4,0){return Ok(());}
        let old=self.old_image(base)?;
        let bounds=self.bounds.ok_or("raster-store.pixel-inverse-bounds")?;
        let sparse=self.run_bytes()!=0;
        let cursor=self.cursor;
        let data=self.owned.as_mut().ok_or("raster-store.pixel-publication-owner")?;
        let new=data.payload.as_ref().ok_or("raster-store.pixel-payload")?.image();
        let columns=(bounds[2]-bounds[0])as usize;
        let at=((bounds[1]as usize+cursor/columns)*old.width as usize+bounds[0]as usize+cursor%columns)*4;
        let before=&old.frames[0].rgba8[at..at+pixels*4];
        let after=&new.frames[0].rgba8[at..at+pixels*4];
        for(offset,(left,right))in before.chunks_exact(4).zip(after.chunks_exact(4)).enumerate(){
            if left!=right{
                data.samples.extend_from_slice(left);
                if sparse{write_pixel_region::push_pixel(&mut data.runs,(cursor+offset)as u32);}
            }
        }
        self.cursor+=pixels;
        Self::receipt(cx,pixels*4,0)
    }

    pub(super) fn step_region(&mut self,operation:&RasterMutation,cx:&mut dyn RasterWork)->Result<(),&'static str>{
        let(layer_id,target)=pixel_target(operation).ok_or("raster-store.pixel-target")?;
        let text=layer_id.len()+target.len();
        if !Self::admit(cx,text+size_of::<RasterMutation>(),text){return Ok(());}
        let bounds=self.bounds.ok_or("raster-store.pixel-inverse-bounds")?;
        let layer_id=copied(layer_id)?;
        let target=copied(target)?;
        let capacity=layer_id.capacity()+target.capacity();
        let data=self.owned.as_mut().ok_or("raster-store.pixel-publication-owner")?;
        let samples=std::mem::take(&mut data.samples);
        let runs=std::mem::take(&mut data.runs);
        data.inverse.push(RasterMutation::WritePixelRegion(write_pixel_region::WritePixelRegion{layer_id,target,x:bounds[0],y:bounds[1],width:bounds[2]-bounds[0],height:bounds[3]-bounds[1],samples,runs}));
        self.phase=Phase::ChildRoot;
        Self::receipt(cx,text+size_of::<RasterMutation>(),capacity)
    }
}
