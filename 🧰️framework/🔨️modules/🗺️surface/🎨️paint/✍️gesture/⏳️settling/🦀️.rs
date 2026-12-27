//! ⏳️ Released strokes keep their previews until the pictures contain them, so the pixels from before never flash and no
//! stroke is drawn twice: each is laid as a patch on the layer's picture, where the compositor shows it with every blend
//! mode, mask and group, and is laid again on every newer picture until [`HeldPreviews`] ends it. The layer's buffer then
//! holds the patched view while the picture itself is kept aside. A preview never outlives its stroke: a failed edit is
//! sent once more (`📮️resend`), and what is lost for good drops its preview and is counted for the shell to tell.
use super::super::{layer_pixel_buffer_key,LayerNode,RasterHost};
use super::held_previews::{patch::{Gradient,Patch,PatchPixels},Held,HeldPreviews,LayerPicture};
use super::live_stroke::LiveStroke;
use super::resend::{Resends,Style};
use super::retouch_preview::{image_key,PreviewBuffer,RetouchPreview};
use super::{EditParams,PaintEditCommand,PaintGesture,PaintTarget};
use canvas::{raster,Affine,Scene,Vec2};
use semio_framework_pixels::RasterImage as PixelImage;
use std::collections::{BTreeMap,HashMap};
use std::sync::Arc;

/// 🎞️ The frames a preview waits before it is dropped when no publication can name it.
pub(crate) const SETTLE_FRAMES:u32=180;
/// 🧺️ The bytes and the previews one surface holds at most; the oldest go first.
pub(crate) const HELD_PREVIEW_BYTES:usize=128<<20;
pub(crate) const HELD_PREVIEW_COUNT:usize=1024;

/// 👻️ What stands over the composite until the composite itself shows the patch.
pub(crate) enum Overlay{Stroke(LiveStroke),Image(Arc<canvas::RasterImage>,Affine)}

impl Overlay{
    fn cost(&self)->usize{match self{Overlay::Stroke(live)=>live.cost(),Overlay::Image(image,_)=>image.width() as usize*image.height() as usize*4}}
    fn draw(&mut self,scene:&mut Scene,world:Affine){
        match self{
            Overlay::Stroke(live)=>for (origin,image) in live.images(){raster::draw_image_arc(scene,image,world*Affine::IDENTITY.translate(Vec2::new(origin[0],origin[1])));},
            Overlay::Image(image,scale)=>raster::draw_image_arc(scene,image,world**scale),
        }
    }
}

pub(crate) struct Preview{patch:Option<Patch>,overlay:Option<Overlay>,world:Affine}

impl Preview{
    fn cost(&self)->usize{self.patch.as_ref().map_or(0,Patch::cost)+self.overlay.as_ref().map_or(0,Overlay::cost)}
}

#[derive(Default)]
struct Picture{serial:u64,tag:Option<String>,named:Option<String>}

/// 🪞️ A buffer showing something on top of its picture: the picture, the presses it was made for (`None` once outdated),
/// those among them that fit the picture and where the two differ.
struct Patched{truth:Arc<PixelImage>,stamp:Option<Vec<u64>>,laid:Vec<u64>,rect:[u32;4]}

#[derive(Default)]
pub(crate) struct HeldStrokes{previews:HeldPreviews<Preview>,fading:Vec<(String,Overlay,Affine)>,pictures:HashMap<String,Picture>,patched:HashMap<String,Patched>,serial:u64,resends:Resends}

impl HeldStrokes{
    /// 🧹️ Releases one tile, preview, picture or buffer per call; `true` once empty.
    pub(crate) fn close_step(&mut self)->bool{
        if let Some(Held{preview:Preview{overlay:Some(Overlay::Stroke(live)),..},..})=self.previews.entries_mut().last_mut(){
            if !live.close_step(){return false;}
        }
        if self.previews.pop().is_some()||self.fading.pop().is_some()||self.resends.pop(){return false;}
        if let Some(key)=self.patched.keys().next().cloned(){self.patched.remove(&key);return false;}
        if let Some(key)=self.pictures.keys().next().cloned(){self.pictures.remove(&key);return false;}
        true
    }
    /// 🎞️ Draws the overlays of the previews the composite does not show yet, oldest first.
    pub(crate) fn draw(&mut self,layers:&[LayerNode],scene:&mut Scene,camera:Affine,isolated:Option<&str>){
        let shown=|id:&str|isolated.is_none_or(|isolated|isolated==id)&&find(layers,id).is_some();
        for (id,overlay,world) in &mut self.fading{
            if shown(id){overlay.draw(scene,camera**world);}
        }
        for held in self.previews.entries_mut(){
            if !shown(&held.layer_id){continue;}
            let world=camera*held.preview.world;
            if let Some(overlay)=held.preview.overlay.as_mut(){overlay.draw(scene,world);}
        }
    }

    pub(crate) fn is_empty(&self)->bool{self.previews.entries().is_empty()&&self.fading.is_empty()&&self.patched.is_empty()&&self.pictures.is_empty()}
}

fn union(a:[u32;4],b:[u32;4])->[u32;4]{[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])]}

fn find<'a>(layers:&'a [LayerNode],id:&str)->Option<&'a LayerNode>{
    layers.iter().find_map(|layer|match layer{
        LayerNode::Pixel{id:layer_id,..} if layer_id==id=>Some(layer),
        LayerNode::Group{id:layer_id,..} if layer_id==id=>Some(layer),
        LayerNode::Group{children,..}=>find(children,id),
        _=>None,
    })
}

/// 🔢️ How many layers and masks paint from `key`.
fn users(layers:&[LayerNode],key:&str)->usize{
    layers.iter().map(|layer|match layer{
        LayerNode::Pixel{id,image_key,mask,..}=>usize::from(image_key.clone().unwrap_or_else(||layer_pixel_buffer_key(id))==key)+usize::from(mask.as_ref().and_then(|mask|mask.descriptor.image_key.as_deref())==Some(key)),
        LayerNode::Group{children,mask,..}=>users(children,key)+usize::from(mask.as_ref().and_then(|mask|mask.descriptor.image_key.as_deref())==Some(key)),
        LayerNode::Adjustment=>0,
    }).sum()
}

impl RasterHost{
    /// 🖼️ The picture of `key`, without the previews laid on it.
    pub(crate) fn picture_of(&self,key:&str)->Option<&Arc<PixelImage>>{
        self.held.patched.get(key).map(|patched|&patched.truth).or_else(||self.buffers.paint.get(key))
    }

    /// 📌️ Installs a picture under `key`; [`RasterHost::settle_held`] lays the previews on it again.
    pub(crate) fn set_picture(&mut self,key:&str,image:Arc<PixelImage>){
        self.held.serial+=1;
        let serial=self.held.serial;
        let picture=self.held.pictures.entry(key.to_owned()).or_default();
        picture.serial=serial;
        picture.tag=None;
        self.held.patched.remove(key);
        self.buffers.paint.insert(key.to_owned(),image);
    }

    /// 🏷️ Notes which published content the picture of `key` holds.
    pub(crate) fn tag_picture(&mut self,key:&str,tag:Option<String>){self.held.pictures.entry(key.to_owned()).or_default().tag=tag;}

    /// 🫂️ Gives `key` the picture of `source`; `false` when it already showed it.
    pub(crate) fn share_picture(&mut self,source:&str,key:&str)->bool{
        let Some(image)=self.picture_of(source).cloned() else{return false};
        let (serial,tag)=self.held.pictures.get(source).map_or((0,None),|picture|(picture.serial,picture.tag.clone()));
        if self.picture_of(key).is_some_and(|current|Arc::ptr_eq(current,&image)){self.tag_picture(key,tag);return false;}
        self.held.patched.remove(key);
        self.buffers.paint.insert(key.to_owned(),image);
        let picture=self.held.pictures.entry(key.to_owned()).or_default();
        picture.serial=serial;
        picture.tag=tag;
        true
    }

    /// 🗑️ Forgets the picture of `key`; `true` when there was one.
    pub(crate) fn forget_picture(&mut self,key:&str)->bool{
        self.held.pictures.remove(key);
        self.held.patched.remove(key);
        self.buffers.paint.remove(key).is_some()
    }

    /// 📢️ Takes the content name the newest publication gives each image key; call before the document of that publication
    /// is synced.
    pub fn name_pictures<'a>(&mut self,names:impl IntoIterator<Item=(&'a str,&'a str)>){
        for picture in self.held.pictures.values_mut(){picture.named=None;}
        for (key,name) in names{self.held.pictures.entry(key.to_owned()).or_default().named=Some(name.to_owned());}
        let (buffers,uploads)=(&self.buffers.paint,&self.uploads);
        self.held.pictures.retain(|key,picture|picture.named.is_some()||buffers.contains_key(key)||uploads.contains(key));
    }

    /// 🧯️ Ends the preview of an edit that could not be dispatched.
    pub fn forget_press(&mut self,press:&str){
        let gone=self.held.previews.remove(press);
        self.held.resends.forget(press);
        self.held.resends.lost+=usize::from(!gone.is_empty());
        self.release_held(gone);
    }

    /// 📵️ Takes a dispatch of `press` that was turned down after it left the host: it is sent once more, and lost when
    /// that is turned down too.
    pub fn reject_press(&mut self,press:&str){
        let style=self.paint_style();
        if self.held.resends.rejected(press,style){
            let gone=self.held.previews.remove(press);
            self.release_held(gone);
        }
        self.queue_resend();
    }

    /// 📉️ How many finished strokes were lost since the last call.
    pub fn take_lost_strokes(&mut self)->usize{std::mem::take(&mut self.held.resends.lost)}

    /// 📌️ The finished strokes still previewed, oldest first, by press id.
    pub fn held_presses(&self)->Vec<&str>{self.held.previews.entries().iter().map(|held|held.press.as_str()).collect()}

    pub(crate) fn publish_presses(&mut self,document:&str){
        if self.held.resends.restarted(super::held_previews::published_session(document)){
            let (gone,lost)=self.held.previews.restart();
            self.held.resends.lost+=lost;
            self.release_held(gone);
        }
        let presses=super::held_previews::published_presses(document);
        let style=self.paint_style();
        let failed=presses.as_ref().map_or_else(Vec::new,|presses|self.held.resends.observe(presses,style));
        self.held.previews.publish(presses);
        let gone=failed.iter().flat_map(|press|self.held.previews.remove(press)).collect();
        self.release_held(gone);
        self.settle_held();
        self.queue_resend();
    }

    pub(crate) fn press_dispatched(&mut self,edit:&PaintEditCommand){
        self.held.previews.dispatched(&edit.press);
        let style=self.paint_style();
        self.held.resends.sent(edit,style);
    }

    fn paint_style(&self)->Style{(self.paint_target,self.brush_size.to_bits(),self.brush_opacity.to_bits(),self.brush_color,self.brush_hardness.to_bits(),self.mask_value)}

    /// 📮️ Makes the next failed edit the pending one, once no stroke is in flight that it would interrupt.
    fn queue_resend(&mut self){
        if self.paint_edit.is_none()&&self.paint_gesture.is_none(){self.paint_edit=self.held.resends.queue.pop_front();}
    }

    fn target_key(&self,id:&str,target:PaintTarget)->Option<String>{
        match target{
            PaintTarget::Pixels=>image_key(&self.document.layers,id),
            PaintTarget::Mask=>match find(&self.document.layers,id)?{
                LayerNode::Pixel{mask,..}|LayerNode::Group{mask,..}=>mask.as_ref()?.descriptor.image_key.clone(),
                LayerNode::Adjustment=>None,
            },
        }
    }

    /// 🎯️ The buffer a patch of this target is laid on: none before its picture arrived or while other layers share it.
    fn patch_key(&self,id:&str,target:PaintTarget)->Option<String>{
        self.target_key(id,target).filter(|key|self.buffers.paint.contains_key(key)&&users(&self.document.layers,key)==1)
    }

    fn finished_preview(&mut self,gesture:&mut PaintGesture)->Preview{
        let world=gesture.world;
        let extent=gesture.extent;
        if let Some(live)=gesture.live.take(){
            return Preview{patch:live.patch(),overlay:Some(Overlay::Stroke(live)),world};
        }
        if let Some(retouch)=gesture.retouch.as_ref(){return Preview{patch:retouch.patch(),overlay:None,world};}
        let (EditParams::Gradient{radial,..},[start,end,..])=(gesture.command.params,gesture.points.as_slice()) else{return Preview{patch:None,overlay:None,world}};
        let (start,end)=(*start,*end);
        let target=if gesture.command.target==PaintTarget::Mask{"mask"}else{"pixels"};
        let selection=self.selection_coverage(&gesture.command.layer_id,target,extent.0,extent.1);
        let fallback=vec![(0,self.brush_color),(65536,[255;4])];
        let stops=if self.pixel_tools.stops.len()<2{fallback}else{self.pixel_tools.stops.clone()};
        let gradient=Gradient{start,end,radial,opacity:f64::from(self.brush_opacity),stops,selection};
        let patch=Patch{extent,rect:[0,0,extent.0,extent.1],pixels:PatchPixels::Gradient(gradient)};
        let overlay=self.gradient_preview(extent,start,end).map(|(image,scale)|Overlay::Image(image,scale));
        Preview{patch:Some(patch),overlay,world}
    }

    /// ⏳️ Holds the preview of the released `gesture`.
    pub(crate) fn settle(&mut self,mut gesture:PaintGesture){
        let (id,target)=(gesture.command.layer_id.clone(),gesture.command.target);
        let seen=self.target_key(&id,target).filter(|key|self.buffers.paint.contains_key(key)).map(|key|self.held.pictures.get(&key).map_or(0,|picture|picture.serial).to_string());
        let preview=self.finished_preview(&mut gesture);
        if let Some(retouch)=gesture.retouch.as_ref(){self.outdate_view(retouch.key());}
        self.held.previews.add(&gesture.command.press,&id,target,seen,preview);
        self.settle_held();
    }

    fn observe_held(&mut self)->Vec<Held<Preview>>{
        let correlated=self.held.previews.correlated();
        let pictures=self.held.previews.entries().iter().map(|held|((held.layer_id.clone(),held.target==PaintTarget::Mask),self.layer_picture(&held.layer_id,held.target,correlated))).collect::<HashMap<_,_>>();
        self.held.previews.observe(|id,target|pictures.get(&(id.to_owned(),target==PaintTarget::Mask)).and_then(|picture|picture.as_ref().map(|picture|LayerPicture{named:picture.named.clone(),shown:picture.shown.clone()})))
    }

    fn layer_picture(&self,id:&str,target:PaintTarget,correlated:bool)->Option<LayerPicture>{
        let key=self.target_key(id,target);
        if !correlated{
            let shown=match key{None=>Some("gone".to_owned()),Some(key)=>self.buffers.paint.contains_key(&key).then(||self.held.pictures.get(&key).map_or(0,|picture|picture.serial).to_string())};
            return Some(LayerPicture{named:String::new(),shown});
        }
        let key=key?;
        let picture=self.held.pictures.get(&key);
        let (held,pending)=(self.buffers.paint.contains_key(&key),self.uploads.contains(&key));
        let named=picture.and_then(|picture|picture.named.clone());
        if !held&&!pending&&named.is_none(){return None;}
        let shown=held.then(||picture.and_then(|picture|picture.tag.clone()).or_else(||(!pending).then(||key.clone()))).flatten();
        Some(LayerPicture{named:named.unwrap_or(key),shown})
    }

    /// 👁️ Ends the previews the publication and the shown pictures end, and lays the rest on the pictures as they are now.
    pub(crate) fn settle_held(&mut self){
        let gone=self.observe_held();
        self.release_held(gone);
    }

    /// 🏁️ One frame of the held previews: what no publication can name expires, the oldest go past the memory bound and
    /// an overlay goes once the composite shows its patch.
    pub(crate) fn advance_held(&mut self){
        let mut gone=self.held.previews.expire(SETTLE_FRAMES);
        gone.extend(self.observe_held());
        gone.extend(self.held.previews.evict(HELD_PREVIEW_BYTES,HELD_PREVIEW_COUNT,Preview::cost));
        self.release_held(gone);
        self.queue_resend();
        if self.composite.pending{return;}
        self.held.fading.clear();
        let laid=self.held.patched.values().flat_map(|patched|patched.laid.iter().copied()).collect::<std::collections::HashSet<_>>();
        for held in self.held.previews.entries_mut(){
            if laid.contains(&held.order){held.preview.overlay=None;}
        }
    }

    fn release_held(&mut self,gone:Vec<Held<Preview>>){
        for held in gone{
            if let Some(overlay)=held.preview.overlay{self.held.fading.push((held.layer_id,overlay,held.preview.world));}
        }
        self.lay_patches();
    }

    /// 🔁️ Marks the view of `key` as no longer what the held previews give.
    pub(crate) fn outdate_view(&mut self,key:&str){
        if let Some(patched)=self.held.patched.get_mut(key){patched.stamp=None;}
    }

    fn show_view(&mut self,key:&str,image:Arc<PixelImage>,rect:[u32;4]){
        let rect=if self.composite.pending{[0,0,image.width,image.height]}else{rect};
        self.composite.changed_within(&image,rect);
        self.buffers.paint.insert(key.to_owned(),image);
    }

    /// 🩹️ Makes every buffer show its picture with exactly the held patches on it, in the order dispatched. The buffer a
    /// retouch stroke in flight previews on is left to that stroke.
    pub(crate) fn lay_patches(&mut self){
        let busy=self.paint_gesture.as_ref().and_then(|gesture|gesture.retouch.as_ref()).map(|retouch|retouch.key().to_owned());
        let mut wanted=BTreeMap::<String,Vec<usize>>::new();
        for (index,held) in self.held.previews.entries().iter().enumerate(){
            if held.preview.patch.is_none(){continue;}
            if let Some(key)=self.patch_key(&held.layer_id,held.target){wanted.entry(key).or_default().push(index);}
        }
        let mut changed=false;
        let unwanted=self.held.patched.keys().filter(|key|!wanted.contains_key(*key)&&busy.as_ref()!=Some(*key)).cloned().collect::<Vec<_>>();
        for key in unwanted{
            let Some(patched)=self.held.patched.remove(&key) else{continue};
            self.show_view(&key,patched.truth,patched.rect);
            changed=true;
        }
        for (key,indexes) in wanted{
            if busy.as_ref()==Some(&key){continue;}
            let entries=self.held.previews.entries();
            let stamp=indexes.iter().map(|&index|entries[index].order).collect::<Vec<_>>();
            let previous=self.held.patched.get(&key);
            if previous.is_some_and(|patched|patched.stamp.as_ref()==Some(&stamp)){continue;}
            let Some(truth)=self.picture_of(&key).cloned() else{continue};
            let extent=(truth.width,truth.height);
            let mut pixels=truth.pixels.clone();
            let (mut laid,mut rect)=(Vec::new(),None);
            for &index in &indexes{
                let Some(patch)=entries[index].preview.patch.as_ref() else{continue};
                if !patch.lay(extent,&mut pixels){continue;}
                laid.push(entries[index].order);
                rect=Some(rect.map_or(patch.rect,|rect|union(rect,patch.rect)));
            }
            let before=previous.map(|patched|patched.rect);
            let image=if laid.is_empty(){Arc::clone(&truth)}else{Arc::new(PixelImage{width:extent.0,height:extent.1,pixels})};
            let rect=rect.or(before).unwrap_or([0;4]);
            let show=!laid.is_empty()||before.is_some();
            self.held.patched.insert(key.clone(),Patched{truth,stamp:Some(stamp),laid,rect});
            if !show{continue;}
            self.show_view(&key,image,before.map_or(rect,|before|union(before,rect)));
            changed=true;
        }
        if changed{self.invalidate_composite();}
    }

    /// 👣️ Puts the preview of a retouch stroke in flight in the buffer of its layer, telling the composite where it differs.
    pub(crate) fn show_preview_buffer(&mut self,(key,image,rect):PreviewBuffer){
        let Some(current)=self.buffers.paint.get(&key).cloned() else{return};
        let patched=self.held.patched.entry(key.clone()).or_insert(Patched{truth:current,stamp:None,laid:Vec::new(),rect});
        patched.stamp=None;
        patched.rect=union(patched.rect,rect);
        let rect=patched.rect;
        self.show_view(&key,image,rect);
        self.invalidate_composite();
    }

    /// ↩️ Gives a layer a retouch gesture previewed on its own pixels back; the gesture must already be taken from the host.
    pub(crate) fn restore_retouch_preview(&mut self,retouch:Option<&RetouchPreview>){
        let Some(retouch)=retouch else{return};
        self.outdate_view(retouch.key());
        self.lay_patches();
    }
}
