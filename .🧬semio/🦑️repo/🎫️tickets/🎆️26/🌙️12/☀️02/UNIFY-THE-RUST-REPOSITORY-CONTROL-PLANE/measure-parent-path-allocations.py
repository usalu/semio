"""🧮 Count actual Rust directory projection allocations on a frozen checkout path corpus."""
from pathlib import Path
import hashlib,json,os,statistics,subprocess
t=Path(__file__).parent;g=t/"🗑️generated";r=g/"routes";path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🪪️identity/🦀️.rs")
probe=r"""
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
static CALLS:AtomicUsize=AtomicUsize::new(0);
static BYTES:AtomicUsize=AtomicUsize::new(0);
struct Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout:Layout)->*mut u8 {
        CALLS.fetch_add(1,Relaxed); BYTES.fetch_add(layout.size(),Relaxed);System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr:*mut u8,layout:Layout){System.dealloc(ptr,layout)}
}
#[global_allocator] static COUNTER:Count=Count;
fn main(){
    let corpus=std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
    let paths:Vec<_>=corpus.lines().collect();
    let mut buf=Vec::with_capacity(corpus.len()+paths.len());
    let start=std::time::Instant::now();CALLS.store(0,Relaxed);BYTES.store(0,Relaxed);
    for p in &paths{let parent=dir_of(p);buf.extend_from_slice(parent.as_bytes());buf.push(10);}
    let us=start.elapsed().as_micros();let calls=CALLS.load(Relaxed);let bytes=BYTES.load(Relaxed);
    eprintln!("{us} {calls} {bytes}");use std::io::Write;std::io::stdout().write_all(&buf).unwrap();
}
"""
cases=r/"pattern-index-corpus.txt";actors={};data={};dig=lambda b:hashlib.sha256(b).hexdigest()
for role,src in [("sealed",Path(".cache/s/cfc0b5c09aaf")/path),("candidate",path)]:
    s=src.read_text();a=s.index("fn clean_path(");b=s.index("pub fn base_of(",a);functions=s[s.index("pub fn normalize_path("):].split("\n}",1)[0]+"\n}\n"+s[a:b].rsplit("///",1)[0]
    f=g/("parent_alloc_"+role+".rs");f.write_text(functions+probe)
    actor=f.with_suffix("");subprocess.run(["rustc","-O",f,"-o",actor],check=True)
    actors[role]=actor;data[role]={"source":dig(functions.encode()),"binary":dig(actor.read_bytes()),"runs":[]}
ref=None
for i in range(7):
    for name in (["sealed","candidate"] if i%2==0 else ["candidate","sealed"]):
        run=subprocess.run([actors[name],cases],capture_output=True,check=True)
        if ref is None:ref=run.stdout
        assert run.stdout==ref
        data[name]["runs"].append(list(map(int,run.stderr.split())))
for d in data.values():d["median"]=list(map(statistics.median,zip(*d["runs"])))
report=dict(paths=len(cases.read_bytes().splitlines()),outputSha256=dig(ref),actors=data)
(r/"parent-path-allocations.json").write_text(json.dumps(report,indent=2));print(report["paths"],{k:d["median"] for k,d in data.items()})
