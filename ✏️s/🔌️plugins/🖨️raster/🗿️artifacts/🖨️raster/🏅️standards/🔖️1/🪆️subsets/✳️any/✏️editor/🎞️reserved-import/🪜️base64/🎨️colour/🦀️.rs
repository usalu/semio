//! 🎨️ Converts the pixels of a file with an embedded colour profile to sRGB, in bounded turns after decoding.
use super::*;
use semio_framework_pixels_colour::{transform_for,ColourTransform};

/// 🧮️ Pixels one turn converts at most.
const PIXELS_PER_TURN:usize=4096;

/// 🧾️ The pending conversion of one import.
#[derive(Default)]
pub(super) struct ColourStage{inspected:bool,transform:Option<Box<ColourTransform>>,done:usize}
impl ColourStage{
 pub(super) fn pending(&self)->bool{self.transform.is_some()}
}

impl PngIngress{
 /// 🔎️ Reads the profile while the file bytes are still here; an unsupported or damaged one refuses the import.
 pub(super) fn inspect_profile(&mut self,bytes:&[u8])->Result<(),OriginalTurnFailure>{
  if self.colour.inspected{return Ok(())}
  self.colour.inspected=true;
  match transform_for(bytes){Ok(transform)=>{self.colour.transform=transform;Ok(())},Err(refusal)=>Err(self.refuse(PngDecodeError::Invalid(refusal.message())))}
 }
 /// 🖌️ Converts the next pixels of the decoded image; `true` once all are sRGB.
 pub(super) fn convert_colour(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.fuel_remaining()==0{return Ok(false)}
  let total=self.image.as_ref().ok_or_else(||ValueError::invariant("Raster decoded image is absent"))?.pixels.len()/4;
  let count=(total-self.colour.done).min(cx.retained_grant().maximum_copy_bytes/4).min(PIXELS_PER_TURN);
  if count==0&&self.colour.done<total{return Ok(false)}
  let copy=count*4;let mut output=None;let(colour,image)=(&mut self.colour,&mut self.image);
  admit_original_construction_settled(cx,&mut self.construction,&mut output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{
   let start=colour.done*4;
   if let(Some(transform),Some(image))=(colour.transform.as_ref(),image.as_mut()){transform.apply(&mut image.pixels[start..start+copy]);}
   colour.done+=count;
   if colour.done==total{colour.transform=None;}
   RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}
  })?;
  Ok(!self.colour.pending())
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
