//! 👣️ A retouch stroke in flight: the released kernels run on a copy of the layer's pixels, and that copy stands in the
//! layer's image buffer, so the compositor draws it with every blend mode, mask and group of the stack.
use super::super::{layer_pixel_buffer_key,LayerNode,RasterHost};
use super::held_previews::patch::{Patch,PatchBlend,PatchPixels};
use super::EditParams;
use semio_framework_pixels::RasterImage as PixelImage;
use semio_framework_pixels_adjust::{LiveBrush,LiveRetouch,Retouch,TonalRange};
use std::sync::Arc;

/// 🖼️ A buffer to show under `key`, differing from the one it replaces only inside the rectangle `[x0,y0,x1,y1]`.
pub(crate) type PreviewBuffer=(String,Arc<PixelImage>,[u32;4]);

pub(crate) struct RetouchPreview{key:String,base:Arc<PixelImage>,live:LiveRetouch,retouch:Retouch,brush:LiveBrush,selection:Option<Vec<u8>>,bounds:Option<[u32;4]>,dirty:bool}

pub(crate) fn image_key(layers:&[LayerNode],id:&str)->Option<String>{
    layers.iter().find_map(|layer|match layer{
        LayerNode::Pixel{id:layer_id,image_key,..} if layer_id==id=>Some(image_key.clone().unwrap_or_else(||layer_pixel_buffer_key(id))),
        LayerNode::Group{children,..}=>image_key(children,id),
        _=>None,
    })
}

impl RetouchPreview{
    /// 🚦️ The preview of a stroke of `tool` on layer `id` with the session brush; `None` for a tool without one or a
    /// layer without pixels.
    pub(crate) fn begin(host:&RasterHost,id:&str,tool:&str,params:EditParams)->Option<Self>{
        let EditParams::Retouch{offset,range}=params else{return None};
        let range=match range{"shadows"=>TonalRange::Shadows,"highlights"=>TonalRange::Highlights,"all"=>TonalRange::All,_=>TonalRange::Midtones};
        let retouch=match tool{"clone"=>Retouch::Clone{offset},"heal"=>Retouch::Heal{offset},"smudge"=>Retouch::Smudge,"dodge"=>Retouch::Dodge{range},"burn"=>Retouch::Burn{range},_=>return None};
        let key=image_key(&host.document.layers,id)?;
        let base=Arc::clone(host.buffers.paint.get(&key)?);
        let byte=|value:f32|(value.clamp(0.0,1.0)*255.0).round() as u8;
        let brush=LiveBrush{size:(f64::from(host.brush_size)*16.0).round().clamp(16.0,16_384.0) as u32,hardness:byte(host.brush_hardness),strength:byte(host.brush_opacity)};
        let selection=host.selection_coverage(id,"pixels",base.width,base.height);
        let live=LiveRetouch::new(retouch,brush,(base.width,base.height),base.pixels.clone(),selection.clone()).ok()?;
        Some(Self{key,base,live,retouch,brush,selection,bounds:None,dirty:false})
    }

    /// 🔁️ Previews `points` again from the stroke's base, after samples were dropped from it.
    pub(crate) fn replay(&mut self,points:&[[f64;2]]){
        let Ok(live)=LiveRetouch::new(self.retouch,self.brush,(self.base.width,self.base.height),self.base.pixels.clone(),self.selection.clone()) else{return};
        self.live=live;
        for &point in points{self.extend(point);}
        self.dirty=true;
    }

    /// 🔑️ The buffer the stroke previews on.
    pub(crate) fn key(&self)->&str{&self.key}

    /// ✍️ Appends a sample in layer pixels.
    pub(crate) fn extend(&mut self,point:[f64;2]){
        let Ok(Some(rect))=self.live.extend([(point[0]*16.0).round() as i32,(point[1]*16.0).round() as i32]) else{return};
        let changed=[rect.x,rect.y,rect.x+rect.width,rect.y+rect.height];
        self.bounds=Some(self.bounds.map_or(changed,|[left,top,right,bottom]|[left.min(changed[0]),top.min(changed[1]),right.max(changed[2]),bottom.max(changed[3])]));
        self.dirty=true;
    }

    /// 🔁️ The buffer to show, when the stroke changed since the last call.
    pub(crate) fn take_shown(&mut self)->Option<PreviewBuffer>{
        if !std::mem::take(&mut self.dirty){return None;}
        let image=PixelImage{width:self.base.width,height:self.base.height,pixels:self.live.pixels().to_vec()};
        Some((self.key.clone(),Arc::new(image),self.bounds?))
    }

    /// 🩹️ The pixels the whole stroke changed from those it started on.
    pub(crate) fn patch(&self)->Option<Patch>{
        let [left,top,right,bottom]=self.bounds?;
        let (after,before,width)=(self.live.pixels(),&self.base.pixels,self.base.width as usize);
        let area=(right-left) as usize*(bottom-top) as usize;
        let (mut pixels,mut mask)=(Vec::with_capacity(area*4),Vec::with_capacity(area));
        for y in top..bottom{
            for x in left..right{
                let at=(y as usize*width+x as usize)*4;
                pixels.extend_from_slice(&after[at..at+4]);
                mask.push(u8::from(after[at..at+4]!=before[at..at+4]));
            }
        }
        Some(Patch{extent:(self.base.width,self.base.height),rect:[left,top,right,bottom],pixels:PatchPixels::Cropped{pixels,blend:PatchBlend::Replace(mask)}})
    }
}
