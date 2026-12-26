import sys,shutil,pathlib
L,S=map(pathlib.Path,sys.argv[1:3])
def edit(rel,pairs):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    p=S/'b'/rel;t=p.read_text()
    for old,new in pairs:
        assert t.count(old)==1,(rel,old[:80],t.count(old));t=t.replace(old,new)
    p.write_text(t)
V='🧰️framework/🔨️modules/🌱️value/♻️retirement/'
head='if !self.original.is_empty()&&!std::mem::needs_drop::<T>()&&T::retirement_element_copy_bytes()!=0&&size_of::<T>()!=0{let count=(body.saturating_sub(size_of::<usize>())/size_of::<T>()).max(1).min(self.original.len());'
src=(L/(V+'📋️collection/🦀️.rs')).read_text()
first=src.index(' fn next_demand(&self,body:usize)',src.index("impl<T:RetireOwned> RetirementCursor for Collection<T>{"))
line=src[first:src.index('\n',first)]
new_line=line.replace(head,'if !self.original.is_empty()&&freed_whole::<T>(){return Ok(crate::RetirementDemand{copy_bytes:size_of::<Vec<T>>(),release_bytes:self.original.capacity()*size_of::<T>(),depth:1,..Default::default()})}'+head)
assert new_line!=line
close='let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};if !self.original.is_empty()&&!std::mem::needs_drop::<T>()'
c=src.index('impl<T:RetireOwned> Collection<T>{');cl=src[c:src.index('\nimpl<T:RetireOwned> Drop for Collection',c)]
new_cl=cl.replace(close,'let work=match record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};if !self.original.is_empty()&&freed_whole::<T>(){let released_bytes=self.original.capacity()*size_of::<T>();*self.original=Vec::new();return RetirementStep::Progress(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes,..Default::default()},work)}if !self.original.is_empty()&&!std::mem::needs_drop::<T>()')
assert new_cl!=cl
doc='/// 🍰️ The most cold elements one slice step releases:'
edit(V+'📋️collection/🦀️.rs',[(line,new_line),(cl,new_cl),(doc,'''/// 🧱️ An element this wide is a block of a bulk buffer, such as a coefficient block of an image.
const BULK_ELEMENT_BYTES:usize=256;
/// 🗑️ Whether a vector of `T` is a bulk buffer, bytes or blocks of plain data: its one backing is freed
/// in one step whatever its length, because nothing in it has to be visited.
fn freed_whole<T:RetireOwned>()->bool{!std::mem::needs_drop::<T>()&&T::retirement_element_copy_bytes()!=0&&(size_of::<T>()==1||size_of::<T>()>=BULK_ELEMENT_BYTES)}
'''+doc)])
edit(V+'🧪️tests/🧮️plain-elements/🦀️.rs',[
 ('            assert_eq!(demand.release_bytes, 0);\n','            assert_eq!(demand.release_bytes, size, "a byte buffer is freed whole");\n'),
 ('            for (path, drained) in [("pack", pack), ("edit", edit)] {\n','            assert_eq!(pack.turns, 1, "{size} bytes at {work}");\n            for (path, drained) in [("pack", pack), ("edit", edit)] {\n'),
])
O='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🦀️.rs'
edit(O,[('maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 };','maximum_capacity_bytes: 16_777_216, maximum_release_bytes: Self::LARGEST_BUFFER_RELEASE_BYTES, maximum_depth: 4_096 };'),
 ('    /// 📐️ The largest indivisible per-step copy demand','    /// 🗑️ The release bytes one turn lends: freeing a buffer costs no time in proportion to its size, and a\n    /// buffer larger than this could never be freed, so a cancelled or finished image import would not end.\n    pub const LARGEST_BUFFER_RELEASE_BYTES: usize = 1 << 29;\n\n    /// 📐️ The largest indivisible per-step copy demand')])
