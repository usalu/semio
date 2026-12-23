//! 🖌️ A brush, pencil or eraser stroke in flight as tiles of layer pixels: every pixel keeps the strongest coverage any
//! segment has laid on it, by the final kernel's rule, so a new sample costs its own segment and never the path before it.
//! Only the tiles a sample changed are rebuilt.
use super::super::RasterImage;
use super::held_previews::patch::{Patch,PatchBlend,PatchPixels};
use semio_framework_pixels::editing::stroke_segment_coverage;
use std::{collections::BTreeMap,sync::Arc};

/// 🧱️ The side of one preview tile in layer pixels.
pub(crate) const LIVE_TILE:u32=256;

/// 🎨️ What a covered pixel shows: one colour, or the transparency checkerboard an erased pixel leaves.
#[derive(Clone,Copy,Debug)]
pub(crate) enum LiveInk{Color([u8;3]),Checker}

struct Tile{coverage:Vec<u8>,pixels:Vec<u8>,image:Option<Arc<RasterImage>>}

pub(crate) struct LiveStroke{extent:(u32,u32),size:f64,hardness:f64,opacity:f64,ink:LiveInk,last:Option<[f64;2]>,selection:Option<Vec<u8>>,tiles:BTreeMap<(u32,u32),Tile>}

impl LiveStroke{
    pub(crate) fn new(extent:(u32,u32),size:f64,hardness:f64,opacity:f64,ink:LiveInk,selection:Option<Vec<u8>>)->Self{
        Self{extent,size,hardness,opacity,ink,selection,last:None,tiles:BTreeMap::new()}
    }

    /// ✍️ Paints the segment from the sample before to `point`, in layer pixels.
    pub(crate) fn extend(&mut self,point:[f64;2]){
        let from=self.last.replace(point).unwrap_or(point);
        let (pair,reach)=([from,point],self.size/2.0);
        let (width,height)=self.extent;
        let left=(from[0].min(point[0])-reach).floor().max(0.0);
        let right=(from[0].max(point[0])+reach).ceil().min(f64::from(width)-1.0);
        let top=(from[1].min(point[1])-reach).floor().max(0.0);
        let bottom=(from[1].max(point[1])+reach).ceil().min(f64::from(height)-1.0);
        if left>right||top>bottom{return;}
        for y in top as u32..=bottom as u32{
            for x in left as u32..=right as u32{
                let coverage=(stroke_segment_coverage(&pair,self.size,self.hardness,x,y,1)*255.0).round() as u8;
                self.cover(x,y,coverage);
            }
        }
    }

    fn cover(&mut self,x:u32,y:u32,coverage:u8){
        if coverage==0{return;}
        let tile=self.tiles.entry((x/LIVE_TILE,y/LIVE_TILE)).or_insert_with(||Tile{coverage:vec![0;(LIVE_TILE*LIVE_TILE) as usize],pixels:vec![0;(LIVE_TILE*LIVE_TILE*4) as usize],image:None});
        let at=((y%LIVE_TILE)*LIVE_TILE+x%LIVE_TILE) as usize;
        if coverage<=tile.coverage[at]{return;}
        tile.coverage[at]=coverage;
        let rgb=match self.ink{LiveInk::Color(rgb)=>rgb,LiveInk::Checker=>[if (x%16<8)==(y%16<8){204}else{255};3]};
        tile.pixels[at*4..at*4+3].copy_from_slice(&rgb);
        let selected=self.selection.as_ref().map_or(255,|selection|selection[(y*self.extent.0+x) as usize]);
        tile.pixels[at*4+3]=(f64::from(coverage)*self.opacity*f64::from(selected)/255.0).round() as u8;
        tile.image=None;
    }

    /// 🖼️ Every touched tile with its origin in layer pixels.
    pub(crate) fn images(&mut self)->impl Iterator<Item=([f64;2],&Arc<RasterImage>)>{
        self.tiles.iter_mut().map(|(&(column,row),tile)|{
            let image=tile.image.get_or_insert_with(||Arc::new(RasterImage::rgba8(LIVE_TILE,LIVE_TILE,Arc::new(tile.pixels.clone()))));
            ([f64::from(column*LIVE_TILE),f64::from(row*LIVE_TILE)],&*image)
        })
    }

    /// 🧮️ The bytes the tiles hold.
    pub(crate) fn cost(&self)->usize{self.tiles.len()*(LIVE_TILE*LIVE_TILE*9) as usize}

    /// 🩹️ The whole stroke as a patch of its layer's picture, cropped to the pixels it covers.
    pub(crate) fn patch(&self)->Option<Patch>{
        let mut bounds:Option<[u32;4]>=None;
        for (&(column,row),tile) in &self.tiles{
            for (at,pixel) in tile.pixels.chunks_exact(4).enumerate(){
                if pixel[3]==0{continue;}
                let (x,y)=(column*LIVE_TILE+at as u32%LIVE_TILE,row*LIVE_TILE+at as u32/LIVE_TILE);
                bounds=Some(bounds.map_or([x,y,x+1,y+1],|[left,top,right,bottom]|[left.min(x),top.min(y),right.max(x+1),bottom.max(y+1)]));
            }
        }
        let [left,top,right,bottom]=bounds?;
        let span=(right-left) as usize;
        let mut pixels=vec![0;span*(bottom-top) as usize*4];
        for y in top..bottom{
            for x in left..right{
                let Some(tile)=self.tiles.get(&(x/LIVE_TILE,y/LIVE_TILE)) else{continue};
                let from=((y%LIVE_TILE)*LIVE_TILE+x%LIVE_TILE) as usize*4;
                let to=((y-top) as usize*span+(x-left) as usize)*4;
                pixels[to..to+4].copy_from_slice(&tile.pixels[from..from+4]);
            }
        }
        let blend=if matches!(self.ink,LiveInk::Checker){PatchBlend::Erase}else{PatchBlend::Over};
        Some(Patch{extent:self.extent,rect:[left,top,right,bottom],pixels:PatchPixels::Cropped{pixels,blend}})
    }

    /// 🧹️ Releases one tile per call; `true` once empty.
    pub(crate) fn close_step(&mut self)->bool{self.tiles.pop_first().is_none()}
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
