from pathlib import Path
import difflib
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).parent
png="🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🦀️.rs"
state="🧰️framework/🔨️modules/🗜️deflate/🧱️inflate-state/🦀️.rs"
inflater="🧰️framework/🔨️modules/🗜️deflate/🚰️inflater/🦀️.rs"
original={n:(root/n).read_text() for n in (png,state,inflater)};files=original.copy()
def replace(n,a,b):
 s=files[n];assert s.count(a)==1,(n,a,s.count(a));files[n]=s.replace(a,b,1)
s=files[png];start=s.index(" fn allocation_step(&mut self)");end=s.index(" fn paged_initializing(",start)
files[png]=s[:start]+" "+(ticket/"png-buffer-allocation-effect-dec13.rs").read_text()+" "+s[end:]
replace(png," pub fn next_copy_byte_demand(&self)->Result<usize,PngDecodeError>{", """ /// ⏱️ Quotes the original work for one non-paged PNG transition.
 pub fn next_nonpaged_work_demand(&self)->Result<u64,PngDecodeError>{
  if self.paged_output.is_some(){return Err(invalid("Paged PNG work requires its own quote"));}
  if matches!(self.phase,"complete"|"transferred"){return Ok(0);}
  if self.pending_range_allocation(){return self.ranges.reserve_one_work_demand().map(|work|work.max(1)).map_err(|_|invalid("PNG range work demand refused"));}
  Ok(1)
 }
 pub fn next_copy_byte_demand(&self)->Result<usize,PngDecodeError>{""")
replace(png,'"allocation"=>self.allocation_step(),','"allocation"=>self.allocation_step(effect),')
replace(png,'fn inflate_step(&mut self,maximum_capacity_bytes:usize)->Result<usize,PngDecodeError>{',"fn inflate_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<usize,PngDecodeError>{")
replace(png,'self.inflater.as_mut().unwrap().reserve_retained_history(maximum_capacity_bytes)','self.inflater.as_mut().unwrap().reserve_retained_history_effect(effect)')
replace(png,'_=>self.inflate_step(grant.maximum_capacity_bytes-receipt.retained_capacity_bytes),','_=>self.inflate_step(effect),')
replace(png,'   let copy=self.next_copy_byte_demand()?;','   if effect.actual().is_some() && self.next_capacity_byte_demand()?>0 { break; }\n   let copy=self.next_copy_byte_demand()?;')
replace(state,'''fn reserve(&mut self, maximum_bytes: usize) -> Result<RetainedInflateAllocationStep, RetainedInflateAllocationError> {''','''fn reserve(&mut self, maximum_bytes: usize) -> Result<RetainedInflateAllocationStep, RetainedInflateAllocationError> {
        let mut marker = None;
        self.reserve_marked(maximum_bytes, &mut marker)
    }

    pub(super) fn reserve_marked(&mut self, maximum_bytes: usize, actual: &mut Option<usize>) -> Result<RetainedInflateAllocationStep, RetainedInflateAllocationError> {''')
replace(state,'''        if self.bytes.try_reserve_exact(exact).is_err() {''','''        if actual.is_some() { return Ok(RetainedInflateAllocationStep::default()) }
        *actual = Some(0);
        let reserved = self.bytes.try_reserve_exact(exact);
        *actual = Some(self.allocated_bytes());
        if reserved.is_err() {''')
replace(inflater,'''    pub fn retained_allocated_bytes(&self) -> usize {''','''    pub fn reserve_retained_history_effect(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedInflateAllocationStep, RetainedInflateAllocationError> {
        let Some(exact) = self.next_retained_allocation_bytes() else { return Ok(RetainedInflateAllocationStep::default()) };
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_capacity_bytes < exact || effect.actual().is_some() || effect.remaining_work_units().unwrap_or(0) == 0 { return Ok(RetainedInflateAllocationStep::default()) }
        if !matches!(effect.performed(1), Ok(true)) { return Err(RetainedInflateAllocationError { kind: ValueRefusalKind::WorkLimit, allocated_bytes: self.retained_allocated_bytes(), reason: "retained inflate allocation work refused" }) }
        match &mut self.history {
            InflateHistory::Cold(_) => Ok(RetainedInflateAllocationStep::default()),
            InflateHistory::Retained(history) => history.reserve_marked(grant.maximum_capacity_bytes, effect.actual()),
        }
    }

    pub fn retained_allocated_bytes(&self) -> usize {''')
patch=[]
for n in (png,state,inflater):patch.extend(difflib.unified_diff(original[n].splitlines(True),files[n].splitlines(True),fromfile="a/"+n,tofile="b/"+n))
(ticket/"png-inflate-marker-dec13.guarded.patch").write_text("".join(patch))
g=ticket/"🗑️generated"
for n,name in ((png,"png-marker-candidate.rs"),(state,"inflate-state-marker-candidate.rs"),(inflater,"inflater-marker-candidate.rs")):(g/name).write_text(files[n])
print("guarded",len(files),"paths")
