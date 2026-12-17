from pathlib import Path
import difflib,re,sys

ticket=Path(__file__).parent.resolve()
helper=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"🗑️generated/visible-owned-cache.CHECK.patch").read_text())
root=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted")
changes={}
def edit(relative,original,updated):
    path=root/relative
    base=scope["staged"][path.resolve()]
    _,text=changes.get(path,(base,base))
    assert text.count(original)==1,(str(path),original[:100])
    changes[path]=(base,text.replace(original,updated,1))
cache="🗃️raster-cache/🦀️.rs"
edit(cache,",AuthenticatedRasterPages,BLOB_PAYLOAD_BYTES",",BLOB_PAYLOAD_BYTES")
edit(cache,'''impl AuthenticatedRasterPages for VerifiedRasterPage<'_>{
 fn page_len(&self,blob:&BlobReference,index:u32)->Option<usize>{let loan=self.page.loan();if loan.root!=blob.root||loan.size!=blob.size||loan.pages!=blob.pages||loan.index!=index{return None}let expected=(blob.size-u64::from(index)*BLOB_PAYLOAD_BYTES).min(BLOB_PAYLOAD_BYTES) as usize;(self.page.bytes().len()==56+expected).then_some(expected)}
 fn pixel(&self,blob:&BlobReference,index:u32,offset:usize)->Option<[u8;4]>{let len=self.page_len(blob,index)?;if offset.checked_add(4)?>len{return None}let mut pixel=[0;4];(self.page.bytes().read_bytes(56+offset,&mut pixel)==4).then_some(pixel)}
}''','''impl VerifiedRasterPage<'_> {
 fn read(&self, blob: &BlobReference, index: u32, offset: usize, samples: &mut [[u8; 4]]) -> bool {
  let loan = self.page.loan();
  if loan.root != blob.root || loan.size != blob.size || loan.pages != blob.pages || loan.index != index {
   return false;
  }
  let expected = (blob.size - u64::from(index) * BLOB_PAYLOAD_BYTES).min(BLOB_PAYLOAD_BYTES) as usize;
  let output = samples.as_flattened_mut();
  self.page.bytes().len() == 56 + expected
   && offset.checked_add(output.len()).is_some_and(|end| end <= expected)
   && self.page.bytes().read_bytes(56 + offset, output) == output.len()
 }
}''')
edit(cache,"let turn_result=rebuild.step(&VerifiedRasterPage{page},turn,effect);",'''let source = VerifiedRasterPage { page };
  let turn_result = rebuild.step(turn, effect, |index, offset, output| source.read(&reference.blob, index, offset, output));''')
rebuild="🏗️raster-rebuild/🦀️.rs"
edit(rebuild,",RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits",",ValueError,ValueRefusalKind")
edit(rebuild,"{AuthenticatedRasterPages,RasterReference}","{BLOB_PAYLOAD_BYTES,RasterReference}")
edit(rebuild,"pub(crate) fn step<P:AuthenticatedRasterPages>(&mut self,pages:&P,turn:OriginalSourceTurnIdentity,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{",'''pub(crate) fn step(&mut self, turn: OriginalSourceTurnIdentity, effect: &mut RetainedAllocationEffect<'_>, read: impl FnOnce(u32, usize, &mut [[u8; 4]]) -> bool) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {''')
edit(rebuild,'''   let d=RetirementDemand{copy_bytes:4+2*std::mem::size_of::<usize>(),depth:1,..Default::default()};
   if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}
   if !effect.performed(1)?{return Err(invalid())}
   let x=(self.at%self.reference.width as usize) as u32;let y=(self.at/self.reference.width as usize) as u32;
   let pixel=self.reference.pixel(pages,x,y).map_err(|_|invalid())?;
   out.push_reserved(pixel).map_err(|_|invalid())?;self.at+=1;
   Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})''','''   const WINDOW_SAMPLES: usize = 1024;
   const SAMPLE_COPY_BYTES: usize = 4 + 2 * std::mem::size_of::<usize>();
   let grant = effect.grant();
   let byte_at = self.at as u64 * 4;
   let index = (byte_at / BLOB_PAYLOAD_BYTES) as u32;
   let offset = byte_at % BLOB_PAYLOAD_BYTES;
   let page_samples = ((BLOB_PAYLOAD_BYTES - offset).min(self.reference.blob.size - byte_at) / 4) as usize;
   let count = page_samples
    .min(WINDOW_SAMPLES)
    .min(out.capacity() - self.at)
    .min(grant.maximum_items)
    .min(grant.maximum_copy_bytes / SAMPLE_COPY_BYTES)
    .min(effect.remaining_work_units()?.min(WINDOW_SAMPLES as u64) as usize);
   if count == 0 || grant.maximum_depth == 0 || !effect.performed(count as u64)? {
    return Ok(Default::default());
   }
   let mut buffer = [[0; 4]; WINDOW_SAMPLES];
   if !read(index, offset as usize, &mut buffer[..count]) {
    return Err(invalid());
   }
   if out.extend_reserved_from_slice(&buffer[..count]) != count {
    return Err(invalid());
   }
   self.at += count;
   Ok(RetainedCloneProgress { copied_items: count, copied_bytes: count * SAMPLE_COPY_BYTES, ..Default::default() })''')
patch="".join("".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}")) for path,(old,new) in changes.items())
Path(sys.argv[1]).write_text(patch)
