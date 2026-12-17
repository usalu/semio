from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"/"jpeg-paged"
base=(generated/"decode-coefficients.rs").read_text()
text=base
def replace(old,new):
 global text
 assert text.count(old)==1,(old,text.count(old))
 text=text.replace(old,new)
replace("samples:Vec<u8>","samples:plane::JpegPagedOctets")
replace("samples:Vec::new()","samples:plane::JpegPagedOctets::default()")
replace('else{64.min(c.cols*c.rows*64-c.samples.len())}', 'else if c.samples.has_reserved_slot(){64.min(c.cols*c.rows*64-c.samples.len())}else{c.samples.next_demand().map_or(usize::MAX,|d|d.copy_bytes)}')
replace('if self.phase=="initialize"&&self.initialize_at<self.component_count*2&&self.initialize_at%2==0{let c=&self.components[self.initialize_at/2];if c.coefficients.len()<c.cols*c.rows{return c.coefficients.next_demand().map_or(usize::MAX,|d|d.capacity_bytes)}}', 'if self.phase=="initialize"&&self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0&&c.coefficients.len()<c.cols*c.rows{return c.coefficients.next_demand().map_or(usize::MAX,|d|d.capacity_bytes)}if self.initialize_at%2==1&&c.samples.len()<c.cols*c.rows*64{return c.samples.next_demand().map_or(usize::MAX,|d|d.capacity_bytes)}}')
replace('if self.allocate_at%2==0{0}else{c.cols*c.rows*64}', '0')
replace('if self.phase=="initialize"&&self.initialize_at<self.component_count*2&&self.initialize_at%2==0{let c=&self.components[self.initialize_at/2];if c.coefficients.len()<c.cols*c.rows{return c.coefficients.next_demand().map_or(usize::MAX,|d|d.depth)}}', 'if self.phase=="initialize"&&self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0&&c.coefficients.len()<c.cols*c.rows{return c.coefficients.next_demand().map_or(usize::MAX,|d|d.depth)}if self.initialize_at%2==1&&c.samples.len()<c.cols*c.rows*64{return c.samples.next_demand().map_or(usize::MAX,|d|d.depth)}}')
needle='  let grant=effect.grant();let mut receipt='
insert="""  if self.phase=="initialize"&&self.initialize_at<self.component_count*2&&self.initialize_at%2==1{
   let c=&mut self.components[self.initialize_at/2];let remaining=c.cols*c.rows*64-c.samples.len();
   if remaining>0{
    let before=effect.performed_work();
    let receipt=if c.samples.has_reserved_slot(){c.samples.fill(0,remaining.min(64),effect)}else{c.samples.reserve(effect)}.map_err(|_|invalid("JPEG sample page refused"))?;
    let work=effect.performed_work().saturating_sub(before);self.work=self.work.saturating_add(work as u64);
    return Ok((self.progress(),receipt));
   }
  }
"""
replace(needle,insert+needle)
replace('if self.allocate_at%2!=0{c.samples.try_reserve_exact(c.cols*c.rows*64).map_err(|_|invalid("JPEG sample allocation refused"))?;}', '')
replace('let before=c.samples.len();c.samples.resize((before+64).min(c.cols*c.rows*64),0);return(c.samples.len()-before)as u64;', 'return 0;')
assert "samples.try_reserve" not in text and "samples.resize" not in text
path="🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"
(ticket/"jpeg-paged-samples.patch").write_text("".join(unified_diff(base.splitlines(True),text.splitlines(True),fromfile="a/"+path,tofile="b/"+path)))
(generated/"decode-samples.rs").write_text(text)
(generated/"📄️plane.rs").write_text((ticket/"jpeg-paged-plane.rs.txt").read_text())
print("staged sample paging")
