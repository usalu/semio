from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"/"jpeg-paged"
base=(generated/"decode.rs").read_text()
text=base
def replace(old,new):
 global text
 assert text.count(old)==1,(old,text.count(old))
 text=text.replace(old,new)
replace("use crate::RasterImage;",'use crate::RasterImage;\n#[path="📄️plane.rs"] mod plane;\nuse plane::JpegPagedPlane;')
replace("coefficients:Vec<[i32;64]>","coefficients:JpegPagedPlane<[i32;64],{usize::MAX}>")
replace("coefficients:Vec::new()","coefficients:JpegPagedPlane::default()")
replace('if self.initialize_at%2==0{256}else{64.min(c.cols*c.rows*64-c.samples.len())}', 'if self.initialize_at%2==0{c.coefficients.next_demand().map_or(usize::MAX,|d|d.copy_bytes)}else{64.min(c.cols*c.rows*64-c.samples.len())}')
replace('pub fn next_capacity_byte_demand(&self)->usize{if self.phase!="allocate"{return 0;}', 'pub fn next_capacity_byte_demand(&self)->usize{if self.phase=="initialize"&&self.initialize_at<self.component_count*2&&self.initialize_at%2==0{let c=&self.components[self.initialize_at/2];if c.coefficients.len()<c.cols*c.rows{return c.coefficients.next_demand().map_or(usize::MAX,|d|d.capacity_bytes)}}if self.phase!="allocate"{return 0;}')
replace('c.cols*c.rows*64*if self.allocate_at%2==0{4}else{1}', 'if self.allocate_at%2==0{0}else{c.cols*c.rows*64}')
replace('pub fn next_depth_demand(&self)->usize{usize::from(self.phase!="complete"&&self.phase!="transferred")}', 'pub fn next_depth_demand(&self)->usize{if self.phase=="initialize"&&self.initialize_at<self.component_count*2&&self.initialize_at%2==0{let c=&self.components[self.initialize_at/2];if c.coefficients.len()<c.cols*c.rows{return c.coefficients.next_demand().map_or(usize::MAX,|d|d.depth)}}usize::from(self.phase!="complete"&&self.phase!="transferred")}')
replace('let grant=effect.grant();self.check()?;let mut receipt=', """self.check()?;
  if self.phase=="initialize"&&self.initialize_at<self.component_count*2&&self.initialize_at%2==0{
   let c=&mut self.components[self.initialize_at/2];
   if c.coefficients.len()<c.cols*c.rows{
    let before=effect.performed_work();
    let receipt=if c.coefficients.has_reserved_slot(){c.coefficients.push([0;64],effect)}else{c.coefficients.reserve(effect)}.map_err(|_|invalid("JPEG coefficient page refused"))?;
    let work=effect.performed_work().saturating_sub(before);self.work=self.work.saturating_add(work as u64);
    return Ok((self.progress(),receipt));
   }
  }
  let grant=effect.grant();let mut receipt=""")
replace('if self.allocate_at%2==0{c.coefficients.try_reserve_exact(c.cols*c.rows).map_err(|_|invalid("JPEG coefficient allocation refused"))?;}else{', 'if self.allocate_at%2!=0{')
replace('c.coefficients.push([0;64]);return 1;', 'return 0;')
assert "coefficients.try_reserve" not in text
path="🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"
(ticket/"jpeg-paged-coefficients.patch").write_text("".join(unified_diff(base.splitlines(True),text.splitlines(True),fromfile="a/"+path,tofile="b/"+path)))
(generated/"decode-coefficients.rs").write_text(text)
(generated/"📄️plane.rs").write_text((ticket/"jpeg-paged-plane.rs.txt").read_text())
print("staged coefficient paging")
