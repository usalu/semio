//! 🩹️ What one finished stroke changes in the picture of its layer, cropped to the pixels it touches, so that it can be laid
//! again over every newer picture until that picture contains it.

/// 🎨️ How the pixels of a patch meet the picture below: painted over it, erasing it by their alpha, or replacing the
/// pixels the mask marks.
pub(crate) enum PatchBlend{Over,Erase,Replace(Vec<u8>)}

/// 🌈️ A gradient of a whole layer, kept as its parameters and sampled when laid.
pub(crate) struct Gradient{pub(crate) start:[f64;2],pub(crate) end:[f64;2],pub(crate) radial:bool,pub(crate) opacity:f64,pub(crate) stops:Vec<(u32,[u8;4])>,pub(crate) selection:Option<Vec<u8>>}

pub(crate) enum PatchPixels{Cropped{pixels:Vec<u8>,blend:PatchBlend},Gradient(Gradient)}

/// 🩹️ A change to a picture of `extent` pixels inside `rect` `[x0,y0,x1,y1]`.
pub(crate) struct Patch{pub(crate) extent:(u32,u32),pub(crate) rect:[u32;4],pub(crate) pixels:PatchPixels}

/// 🧮️ Lays the straight-alpha `source` over `target` pixel.
pub(crate) fn over(target:&mut [u8],source:[u8;4]){
    let (above,below)=(f64::from(source[3])/255.0,f64::from(target[3])/255.0);
    let alpha=above+below*(1.0-above);
    if alpha<=0.0{return;}
    for channel in 0..3{target[channel]=((f64::from(source[channel])*above+f64::from(target[channel])*below*(1.0-above))/alpha).round() as u8;}
    target[3]=(alpha*255.0).round() as u8;
}

impl Patch{
    pub(crate) fn cost(&self)->usize{
        match &self.pixels{
            PatchPixels::Cropped{pixels,blend}=>pixels.len()+match blend{PatchBlend::Replace(mask)=>mask.len(),_=>0},
            PatchPixels::Gradient(gradient)=>gradient.selection.as_ref().map_or(0,Vec::len)+gradient.stops.len()*8,
        }
    }

    /// 🖌️ Lays the patch on an RGBA picture of `extent`; a picture of another size stays as it is.
    pub(crate) fn lay(&self,extent:(u32,u32),image:&mut [u8])->bool{
        if extent!=self.extent{return false;}
        let [left,top,right,bottom]=self.rect;
        let (width,span)=(extent.0 as usize,(right-left) as usize);
        for y in top..bottom{
            for x in left..right{
                let at=(y as usize*width+x as usize)*4;
                let local=(y-top) as usize*span+(x-left) as usize;
                let target=&mut image[at..at+4];
                match &self.pixels{
                    PatchPixels::Cropped{pixels,blend}=>{
                        let source=[pixels[local*4],pixels[local*4+1],pixels[local*4+2],pixels[local*4+3]];
                        match blend{
                            PatchBlend::Over=>if source[3]>0{over(target,source)},
                            PatchBlend::Erase=>target[3]=((u32::from(target[3])*u32::from(255-source[3])+127)/255) as u8,
                            PatchBlend::Replace(mask)=>if mask[local]!=0{target.copy_from_slice(&source)},
                        }
                    }
                    PatchPixels::Gradient(gradient)=>{
                        let (dx,dy)=(gradient.end[0]-gradient.start[0],gradient.end[1]-gradient.start[1]);
                        let length=dx*dx+dy*dy;
                        if !(length>0.0){return false;}
                        let (px,py)=(f64::from(x)+0.5-gradient.start[0],f64::from(y)+0.5-gradient.start[1]);
                        let position=if gradient.radial{((px*px+py*py)/length).sqrt()}else{(px*dx+py*dy)/length};
                        let mut color=super::super::super::pixel_tools::gradient_color(&gradient.stops,position);
                        let selected=gradient.selection.as_ref().map_or(255,|selection|selection[y as usize*width+x as usize]);
                        color[3]=(f64::from(color[3])*gradient.opacity*f64::from(selected)/255.0).round() as u8;
                        if color[3]>0{over(target,color);}
                    }
                }
            }
        }
        true
    }
}
