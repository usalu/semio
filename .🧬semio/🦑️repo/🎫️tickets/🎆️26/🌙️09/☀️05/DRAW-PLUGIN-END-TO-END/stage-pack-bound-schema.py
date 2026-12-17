from pathlib import Path
import difflib
p=Path(__file__).parent
f=Path("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📦️document/🦀️.rs")
before=f.read_text();s=before
needle=" phase:Phase,offset:usize,chunk_offset:usize,input_work:usize,source_complete:bool,chunk_complete:bool,\n"
assert s.count(needle)==1
s=s.replace(needle,needle+" bound_source:Option<(semio_framework_replication_wire_core::OriginalWireSourceIdentity,(usize,usize))>,expected_schema:Option<[u8;32]>,\n",1)
needle=" pub fn record(limits:PackLimits,length:usize,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Self,PackRefusal>{Self::declared(limits,length,maximum,false,effect)}\n"
assert s.count(needle)==1
addition=""" /// 🔐️ Binds a record driver to one source, range and exact declared schema before verification.
 pub fn record_bound<S:RetainedWireByteSource+?Sized>(source:&S,range:(usize,usize),schema:[u8;32],limits:PackLimits,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Self,PackRefusal>{
  let identity=source.original_source_identity();if range.0>range.1||range.1>identity.extent{return Err(invalid("bound Pack source range"))}
  let mut driver=Self::declared(limits,range.1-range.0,maximum,false,effect)?;driver.bound_source=Some((identity,range));driver.expected_schema=Some(schema);Ok(driver)
 }
"""
s=s.replace(needle,needle+addition,1)
needle="phase:Phase::Anchor,offset:0,chunk_offset:0,input_work:0,source_complete:false,chunk_complete:false,"
assert s.count(needle)==1
s=s.replace(needle,needle+"bound_source:None,expected_schema:None,",1)
needle="  self.last_work=0;match self.phase{"
assert s.count(needle)==1
s=s.replace(needle,"  if self.bound_source.is_some_and(|(source,bound)|source!=input.original_source_identity()||bound!=range){return Err(invalid(\"bound Pack source changed\"))}\n"+needle,1)
needle="Phase::Schema=>{self.last_work=1;if !self.intrinsic{self.segment.replay()?;"
assert s.count(needle)==1
s=s.replace(needle,"Phase::Schema=>{self.last_work=1;if !self.intrinsic{if self.expected_schema.is_some_and(|expected|self.verified.as_ref().is_none_or(|catalog|catalog.manifest.schema_hash!=expected)){return Err(invalid(\"bound Pack schema mismatch\"))}self.segment.replay()?;",1)
(p/"pack-bound-schema.DRAFT.patch").write_text("".join(difflib.unified_diff(before.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="a/"+str(f),tofile="b/"+str(f))))
