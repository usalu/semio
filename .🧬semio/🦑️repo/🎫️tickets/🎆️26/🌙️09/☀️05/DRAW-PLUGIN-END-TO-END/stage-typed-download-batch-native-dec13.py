"""🧷 Stage atomic funded multi-page typed download reads."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
from hashlib import sha256
import json
t=Path(__file__).parent;g=t/"🗑️generated"
source=g/"wgpu-typed-download-confirmed-close-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="32c7566a20c62df040e7ccc6ea3ed41a38b03bd77ee8100b1555fabde1f1747c"
with ZipFile(source) as z:data={n:z.read(n) for n in z.namelist()}
m=json.loads(data.pop("stage.json"))
def path(suffix):
 found=[p for p in m["bases"] if p.endswith(suffix)]
 assert len(found)==1,(suffix,found)
 return found[0]
def replace(s,a,b):
 assert s.count(a)==1,(a,s.count(a))
 return s.replace(a,b)
decl=path("/📜️declaration/🎞️media/🦀️.rs")
component=path("/📥️staging/🧱️components/🦀️.rs")
schema=path("/🧬️schema/📜️jobs.wit")
exports=path("/🎟️context/🌉️call/🎭️exports/🦀️.rs")
s=data["tree/"+decl].decode()
s=replace(s,"pub const ARTIFACT_OUTPUT_CHUNK_BYTES: usize = 4_096;","pub const ARTIFACT_OUTPUT_CHUNK_BYTES: usize = 4_096;\n\n/// 📚 Maximum independently retained pages in one typed download turn.\npub const ARTIFACT_TYPED_DOWNLOAD_BATCH_PAGES: usize = 16;")
s=replace(s,"pub enum TypedDownloadRead { Chunk(Vec<u8>), Complete, Pending, Unknown }","pub enum TypedDownloadRead { Chunks(Vec<Vec<u8>>), Complete, Pending, Unknown }")
marker="    pub fn take_chunk_original(&self,receiver:"
method="""    /// 📚 Atomically funds and transfers a bounded set of original chunks.
    pub fn take_chunks_original(&self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Vec<Vec<u8>>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        cx.original_source_parent()?;
        if !self.is_sealed() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original media chunk source is not sealed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let mut state = match self.inner.state.try_lock() { Ok(state) => state, Err(_) => return Ok(None) };
        let grant = cx.retained_grant();
        let header = std::mem::size_of::<Vec<Vec<u8>>>();
        let page_copy = std::mem::size_of::<Vec<u8>>() + 4 * std::mem::size_of::<usize>() + std::mem::size_of::<bool>();
        let page_capacity = std::mem::size_of::<Vec<u8>>();
        if grant.maximum_depth == 0 { return Ok(None); }
        let count = state.chunks.len().min(ARTIFACT_TYPED_DOWNLOAD_BATCH_PAGES)
            .min(grant.maximum_items.saturating_sub(1))
            .min(grant.maximum_copy_bytes.saturating_sub(header) / page_copy)
            .min(grant.maximum_capacity_bytes / page_capacity)
            .min(cx.fuel_remaining().saturating_sub(1).min(usize::MAX as u64) as usize);
        if count == 0 || grant.maximum_copy_bytes < header { return Ok(None); }
        let mut pages = Vec::new();
        pages.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "typed download batch receiver allocation refused"))?;
        let capacity = pages.capacity() * page_capacity;
        if capacity > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "typed download batch receiver exceeds its grant").into()); }
        cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress {
            copied_items: count + 1, copied_bytes: header + count * page_copy, retained_capacity_bytes: capacity, ..Default::default()
        })?;
        cx.consume_fuel((count + 1) as u64);
        for _ in 0..count {
            let chunk = state.chunks.pop().expect("preflighted original chunk");
            let remaining = self.inner.bytes_remaining.load(std::sync::atomic::Ordering::Acquire);
            self.inner.bytes_remaining.store(remaining.checked_sub(chunk.len()).expect("original queued media extent"), std::sync::atomic::Ordering::Release);
            pages.push(chunk);
        }
        self.inner.remaining.store(state.chunks.len(), std::sync::atomic::Ordering::Release);
        Ok(Some(pages))
    }

"""
s=replace(s,marker,method+marker);data["tree/"+decl]=s.encode()
s=data["tree/"+component].decode()
old="""        let mut receiver = None;
        let mut terminal = false;
        if !output.chunks.take_chunk_original(&mut receiver, &mut terminal, cx)? { return Ok(TypedDownloadRead::Pending) }
        if let Some(chunk) = receiver { return Ok(TypedDownloadRead::Chunk(chunk)) }
        Ok(TypedDownloadRead::Pending)"""
new="""        match output.chunks.take_chunks_original(cx)? {
            Some(pages) => Ok(TypedDownloadRead::Chunks(pages)),
            None => Ok(TypedDownloadRead::Pending),
        }"""
s=replace(s,old,new);data["tree/"+component]=s.encode()
s=data["tree/"+schema].decode();s=replace(s,"variant typed-download-read { chunk(list<u8>), complete, pending, unknown }","variant typed-download-read { chunks(list<list<u8>>), complete, pending, unknown }");data["tree/"+schema]=s.encode()
s=data["tree/"+exports].decode();s=replace(s,"Ok(TypedDownloadRead::Chunk(bytes))","Ok(TypedDownloadRead::Chunks(bytes))");s=replace(s,"JobsWire::TypedDownloadRead::Chunk(bytes)","JobsWire::TypedDownloadRead::Chunks(bytes)");data["tree/"+exports]=s.encode()
for p in (decl,component,schema,exports):m["outputs"][p]=sha256(data["tree/"+p]).hexdigest()
m["id"]="wgpu-typed-download-batch-native-dec13";m["title"]="Batch Funded Typed Download Pages";m["parent"]={"name":source.name,"sha256":sha256(source.read_bytes()).hexdigest()}
data["stage.json"]=json.dumps(m,ensure_ascii=False,sort_keys=True).encode()
out=g/"wgpu-typed-download-batch-native-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED,compresslevel=3) as z:
 for name,value in sorted(data.items()):z.writestr(name,value)
with ZipFile(out) as z:assert z.testzip() is None
print(json.dumps({"archive":out.name,"sha256":sha256(out.read_bytes()).hexdigest(),"bases":len(m["bases"])}))
