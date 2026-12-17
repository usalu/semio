"""🧪 Run the isolated current queue source against cached genuine job effects."""
from pathlib import Path
import difflib,hashlib,json,os,shutil,subprocess,sys

T=Path(__file__).resolve().parent
R=next(p for p in T.parents if (p/"AGENTS.md").exists())
G=T/"🗑️generated"/"queue-cold-native-check"
M=R/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media"
CACHE=R/".cache/b/r/m/u/l/p43afb/debug/build"
if G.exists(): shutil.rmtree(G)
shutil.copytree(M,G/"media")
picker=G/"media/📥️original-media/picker-read-test.rs"
picker.write_text(picker.read_text()+"\nuse crate::original_media::guest::OriginalMediaMetadata;\n")
slots=G/"media/🗃️slots/🦀️.rs"
s=slots.read_text(); n="    pub(super) fn table_bytes(slots: usize) -> usize {"
assert n in s
slots.write_text(s.replace(n,"    pub(super) fn maximum_tail_page_bytes(slots: usize) -> usize {\\n        slots.min(SLOTS_PER_PAGE) * size_of::<Option<Chunk>>()\\n    }\\n\\n"+n,1).replace("\\n","\n"))
producer=G/"media/📤️producer/🦀️.rs"
s=producer.read_text(); n="    /// 🫴️ Publishes one original allocation only while the actual caller funds both receiving authorities."
addition="""    /// 📐️ Quotes the next push and any cold tail page; contention uses the maximum page size.
    pub fn next_original_push_demand(&self) -> RetirementDemand {
        let mut demand = Self::original_push_demands();
        let backing = match self.inner.state.try_lock() {
            Ok(state) if state.chunks.can_push() => state.chunks.tail_page_bytes(),
            Ok(_) => 0,
            Err(_) => ArtifactOutputPages::maximum_tail_page_bytes(self.inner.slots),
        };
        demand.copy_bytes += backing;
        demand.capacity_bytes = backing;
        demand
    }

"""
assert n in s; producer.write_text(s.replace(n,addition+n,1))
test=G/"media/📤️producer/🧪️tests/🦀️.rs"
s=test.read_text()
a="        if matches!(index,0|64) {"
b='        let demanded=chunks.next_original_push_demand();\n        if matches!(index,0|64) {\n            assert_eq!((demanded.copy_bytes,demanded.capacity_bytes),(header+page,page));\n            let old=RetainedCloneGrant{maximum_copy_bytes:header,maximum_capacity_bytes:0,..stock()};\n            assert!(!cx.with_retained_loan(old,|cx|chunks.push_original(&mut source,Some(&credit),cx)).unwrap());\n            assert_eq!(cx.retained_progress(),before);\n            assert_eq!(source.as_ref().unwrap().as_ptr(),borrowed);'
assert a in s;s=s.replace(a,b,1)
a="            let exactly=RetainedCloneGrant{maximum_capacity_bytes:page,maximum_copy_bytes:header+page,..stock()};"
b="            let exactly=RetainedCloneGrant{maximum_capacity_bytes:demanded.capacity_bytes,maximum_copy_bytes:demanded.copy_bytes,..stock()};"
assert a in s;s=s.replace(a,b,1)
a="        assert!(chunks.push_original(&mut source,Some(&credit),&mut cx).unwrap());"
b="""        let demanded=chunks.next_original_push_demand();
        assert_eq!((demanded.copy_bytes,demanded.capacity_bytes),(header,0));
        let exactly=RetainedCloneGrant{maximum_copy_bytes:demanded.copy_bytes,maximum_capacity_bytes:demanded.capacity_bytes,..stock()};
        assert!(cx.with_retained_loan(exactly,|cx|chunks.push_original(&mut source,Some(&credit),cx)).unwrap());"""
assert a in s;s=s.replace(a,b,1)
s += """
#[test]
fn cold_demand_is_conservative_during_queue_contention_and_retires_originals() {
    let chunks = ArtifactOutputChunks::new(65 * 4096);
    let mut parent = parent(32768);
    let mut source = Some(vec![1, 2, 3]);
    let original = source.as_ref().unwrap().as_ptr();
    let guard = chunks.inner.state.try_lock().unwrap();
    let demand = chunks.next_original_push_demand();
    let page = 64 * size_of::<Option<Vec<u8>>>();
    assert_eq!(demand.capacity_bytes, page);
    assert_eq!(demand.copy_bytes, ArtifactOutputChunks::original_push_demands().copy_bytes + page);
    let mut cx = parent.lend_context();
    let before = cx.retained_progress();
    assert!(!chunks.push_original(&mut source, None, &mut cx).unwrap());
    assert_eq!(before, cx.retained_progress());
    assert_eq!(original, source.as_ref().unwrap().as_ptr());
    drop(cx);
    drop(guard);
    let mut cx = parent.lend_context();
    close((source, chunks), &mut cx);
    drop(cx);
    parent.retire(stock());
}
"""
test.write_text(s)
meta=CACHE/"semio-plugin-decl-media/afe96e5a19c3052b/fingerprint/lib-semio_plugin_decl_media.json"
d=json.loads(meta.read_text())
index={q.with_suffix("").read_text().strip():q for q in CACHE.glob("*/*/fingerprint/lib-*.json") if q.with_suffix("").is_file()}
args=[str(G/"media/🦀️.rs"),"--test","--edition=2021","--crate-name","semio_plugin_decl_media","-Zthreads=1","-Cdebuginfo=0","-o",str(G/"test")]
for out in CACHE.glob("*/*/out"): args.append("-Ldependency="+str(out))
for _,name,_,digest in d["deps"]:
 q=index[digest.to_bytes(8,"little").hex()]
 f=list((q.parents[1]/"out").glob("lib"+name+"-*.rlib"))
 assert len(f)==1,(name,q,f)
 args.append("--extern="+name+"="+str(f[0]))
 meta=f[0].with_suffix(".rmeta")
 if meta.exists(): args.append("--extern="+name+"="+str(meta))
rsp=G/"compile.rsp";rsp.write_text("\n".join(args)+"\n")
env={**os.environ,"CARGO_MANIFEST_DIR":str(M/"📦️packages/🦀️rust")}
cmd=["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","@"+str(rsp)]
with (G/"compile.log").open("w") as log:
 r=subprocess.run(cmd,cwd=R,env=env,stdout=log,stderr=log)
if r.returncode:
 print((G/"compile.log").read_text()[-8000:]);sys.exit(r.returncode)
r=subprocess.run([str(G/"test"),"original_output_producer::tests::","--nocapture"],cwd=R,env=env,text=True,capture_output=True)
print(r.stdout,r.stderr)
sys.exit(r.returncode)
