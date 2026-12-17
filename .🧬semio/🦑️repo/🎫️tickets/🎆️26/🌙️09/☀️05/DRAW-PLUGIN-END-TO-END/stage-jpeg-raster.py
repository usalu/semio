from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"/"jpeg-paged"
base=(generated/"decode-samples.rs").read_text()
text=base
def replace(old,new):
 global text
 assert text.count(old)==1,(old,text.count(old))
 text=text.replace(old,new)
text=text.replace("RasterImage","PagedRaster")
replace('256.min(self.width*self.height*4-self.image.pixels.len())','plane::rgba_demand(&self.image.samples,self.width*self.height-self.image.samples.len()).map_or(usize::MAX,|d|d.copy_bytes)')
replace('if self.phase!="allocate"{return 0;}if self.allocate_at<self.component_count*2{let c=&self.components[self.allocate_at/2];0}else{self.width*self.height*4}', 'if self.phase=="initialize"&&self.initialize_at>=self.component_count*2&&self.image.samples.len()<self.width*self.height{return plane::rgba_demand(&self.image.samples,self.width*self.height-self.image.samples.len()).map_or(usize::MAX,|d|d.capacity_bytes)}0')
replace('usize::from(self.phase!="complete"&&self.phase!="transferred")}', 'if self.phase=="initialize"&&self.initialize_at>=self.component_count*2&&self.image.samples.len()<self.width*self.height{return plane::rgba_demand(&self.image.samples,self.width*self.height-self.image.samples.len()).map_or(usize::MAX,|d|d.depth)}usize::from(self.phase!="complete"&&self.phase!="transferred")}')
needle='  let grant=effect.grant();let mut receipt='
insert="""  if self.phase=="initialize"&&self.initialize_at>=self.component_count*2&&self.image.samples.len()<self.width*self.height{
   let remaining=self.width*self.height-self.image.samples.len();let before=effect.performed_work();
   let receipt=plane::rgba_fill(&mut self.image.samples,remaining,effect).map_err(|_|invalid("JPEG raster page refused"))?;
   let work=effect.performed_work().saturating_sub(before);self.work=self.work.saturating_add(work as u64);
   return Ok((self.progress(),receipt));
  }
"""
replace(needle,insert+needle)
replace('self.image.pixels.is_empty()','self.image.samples.is_empty()')
replace('self.image.pixels.try_reserve_exact(self.width*self.height*4).map_err(|_|invalid("JPEG output allocation refused"))?;','')
replace('if self.image.pixels.len()<self.width*self.height*4{let before=self.image.pixels.len();self.image.pixels.resize((before+256).min(self.width*self.height*4),0);return(self.image.pixels.len()-before)as u64;}','if self.image.samples.len()<self.width*self.height{return 0;}')
replace('let at=self.pixels*4;self.image.pixels[at..at+4].copy_from_slice(&[r.round().clamp(0.,255.)as u8,g.round().clamp(0.,255.)as u8,b.round().clamp(0.,255.)as u8,255]);','self.image.samples[self.pixels]=[r.round().clamp(0.,255.)as u8,g.round().clamp(0.,255.)as u8,b.round().clamp(0.,255.)as u8,255];')
assert "image.pixels" not in text
path="🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"
(ticket/"jpeg-paged-raster.patch").write_text("".join(unified_diff(base.splitlines(True),text.splitlines(True),fromfile="a/"+path,tofile="b/"+path)))
(generated/"decode-raster.rs").write_text(text)
(generated/"📄️plane.rs").write_text((ticket/"jpeg-paged-plane.rs.txt").read_text())
print("staged paged JPEG raster")
