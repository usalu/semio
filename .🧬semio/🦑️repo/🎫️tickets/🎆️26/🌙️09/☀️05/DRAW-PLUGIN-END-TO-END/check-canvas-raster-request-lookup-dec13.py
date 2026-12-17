"""📏 Compare original request semantics and lookup comparisons against SQLite."""
import json
import os
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-request-lookup-r2-dec13"
parent = "wgpu-mounted-canvas-raster-owner-keys-dec13"

def rust_string(value):
    return json.dumps(value,ensure_ascii=False)

def read_packet(stage):
    with ZipFile(generated / (stage + ".zip")) as source:
        path, = (p for p in source.namelist() if p.endswith("🪣️packet-image-and-blend/🦀️.rs"))
        return source.read(path).decode()

def instrument(code, indexed):
    start = code.index("const CANVAS_RASTER_LOOKUP_BUCKETS:") if indexed else code.index("/// 🧺 Owns bounded raster requests")
    end = code.index("/// 🧺 Retains a request, decoder and paid finalizer",start)
    collector = code[start:end].replace(", semio_framework_value::RetireOwned", "").replace("#[derive(semio_framework_value::RetireOwned)]\n","").replace("pub(super) fn ","fn ")
    if indexed:
        match = "        let matches = |request: &CanvasRasterRequest| {\n"
        assert collector.count(match)==1
        return collector.replace(match,match+"            comparisons();\n")
    collector = collector.replace(".any(|request| request.key == key)", ".any(|request| { comparisons(); request.key == key })")
    predecessor = ".position(|request| request.asset_source.is_some()\n            && request.surface_id == surface && request.layer_id == asset)"
    assert collector.count(predecessor)==1
    return collector.replace(predecessor, ".position(|request| { comparisons(); request.asset_source.is_some() && request.surface_id == surface && request.layer_id == asset })")

fixture = json.loads((ticket/"canvas-raster-request-lookup-dec13.json").read_text())
max_requests = fixture["max_requests"]
max_source_bytes = fixture["max_source_bytes"]
sources = fixture["source"]
db = sqlite3.connect(":memory:")
db.execute("create table queue(position integer primary key, kind text, surface text, item text, source text, bytes integer)")
held = []
def bytes_held():
    return db.execute("select coalesce(sum(bytes),0) from queue").fetchone()[0]
def status(step):
    op, *args = step
    if op in ("take","publish"):
        row = db.execute("select * from queue order by position limit 1").fetchone()
        if row is None:
            return "Empty"
        position,kind,surface,item,source,length = row
        if op == "publish":
            if kind=="asset":
                return "Invalid"
            if item=="busy":
                return "Busy"
        db.execute("delete from queue where position = ?",(position,))
        if op=="take":
            held.append(row[1:])
            return f"{surface}/{item}"
        return "Published"
    if op == "restore":
        row = held[args[0]]
        db.execute("insert into queue values ((select coalesce(min(position),0)-1 from queue),?,?,?,?,?)",row)
        return "Restored"
    surface,item,source = args
    if op=="asset" and not item:
        return "Invalid"
    previous = db.execute("select source from queue where kind=? and surface=? and item=? order by position limit 1",(op,surface,item)).fetchone()
    if op=="asset" and previous is not None:
        return "Ok" if previous[0]==source else "DuplicateKey"
    if not sources[source].startswith("data:"):
        return "Invalid"
    size = sum(len(text.encode()) for text in (surface,item,sources[source]))
    if db.execute("select count(*) from queue").fetchone()[0]>=max_requests or bytes_held()+size>max_source_bytes:
        return "Capacity"
    if previous is not None:
        return "DuplicateKey"
    db.execute("insert into queue values ((select coalesce(max(position),0)+1 from queue),?,?,?,?,?)",(op,surface,item,source,size))
    return "Ok"

bindings = {source:f"s{index}" for index,source in enumerate(sources)}
setup = "\n".join(f"let {bindings[identity]}=String::from({rust_string(data)});" for identity,data in sources.items())
cases = []
for i,step in enumerate(fixture["steps"],1):
    expected = status(step)
    op,*args = step
    if op in ("layer","asset"):
        method = "collect_asset" if op=="asset" else "collect"
        surface,item,source = args
        observe = f'q.{method}({rust_string(surface)},{rust_string(item)},&{bindings[source]}).map(|_|"Ok".to_string()).unwrap_or_else(|e|format!("{{e:?}}"))'
    elif op=="take":
        observe = 'match q.take_next_owned(){Some(request)=>{let label=format!("{}/{}",request.surface_id,request.layer_id); held.push(Some(request)); label},None=>"Empty".to_string()}'
    elif op=="restore":
        observe = f'{{q.restore_next_owned(held[{args[0]}].take().unwrap());"Restored".to_string()}}'
    else:
        observe = 'match q.publish_next(){Ok(true)=>"Published",Ok(false)=>"Empty",Err(RasterUploadRefusal::Busy)=>"Busy",Err(RasterUploadRefusal::Invalid(_))=>"Invalid"}.to_string()'
    cases.append(f'assert_eq!({observe},{rust_string(expected)},"operation {i}"); assert_eq!(q.source_bytes,{bytes_held()},"source bytes after {i}");')

prelude = """
#![allow(dead_code)]
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
static COMPARES:AtomicUsize=AtomicUsize::new(0);
fn comparisons(){COMPARES.fetch_add(1,Relaxed);}
const RASTER_UPLOAD_KEY_BYTE_CAPACITY:usize=4096;
const RASTER_UPLOAD_BYTE_CAPACITY:usize=1<<20;
pub enum RasterUploadRefusal{ Busy, Invalid(&'static str) }
fn queue_canvas_image_upload_sized(surface:&str,item:&str,_:&str)->(Result<String,RasterUploadRefusal>,Option<(u32,u32)>){
    (if item=="busy"{Err(RasterUploadRefusal::Busy)}else{Ok(canvas_raster_key("canvas-image:",surface,item).unwrap())},None)
}
"""
benchmark = """
    let mut many=CanvasRasterRequests::new(1024,1<<20);
    let source = "data:image/png;base64,AAAA";
    COMPARES.store(0,Relaxed);
    for i in 0..1024 {
        let id=format!("asset-{i}");
        many.collect_asset("scene",&id,source).unwrap();
    }
    for i in 0..1024 {
        let id=format!("asset-{i}");
        many.collect_asset("scene",&id,source).unwrap();
    }
    println!("{}", COMPARES.load(Relaxed));
    for i in 0..1024 {
        let id=format!("asset-{i}");
        assert_eq!(many.take_next_owned().unwrap().layer_id,id);
    }
    assert!(many.take_next_owned().is_none());
"""
collision_case = """
    let mut collisions=CanvasRasterRequests::new(64,1<<20);
    let mut ids=Vec::new();
    for index in 0..100_000 {
        let id=format!("collision-{index}");
        if canvas_raster_bucket("s",&id,true)==0 {
            collisions.collect_asset("s",&id,"data:image/png;base64,AAAA").unwrap();
            ids.push(id);
            if ids.len()==64 { break; }
        }
    }
    assert_eq!(ids.len(),64);
    assert!(matches!(collisions.collect_asset(&"x".repeat(5000),"a","data:image/png;base64,AAAA"),Err(CanvasRasterRequestError::Invalid)));
    for id in ids {
        assert_eq!(collisions.collect_asset("s",&id,"data:image/png;base64,AAAA").unwrap(),canvas_raster_key("canvas-asset:","s",&id).unwrap());
    }
"""
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
counts=[]
for stage,indexed in [(parent,False),(name,True)]:
    rust = prelude+instrument(read_packet(stage),indexed)
    rust += f"\nfn main() {{ let mut q=CanvasRasterRequests::new({max_requests},{max_source_bytes}); let mut held=Vec::new();\n"
    rust += setup+"\n"+"\n".join(cases)+"\n"+benchmark+(collision_case if indexed else "")+"\n}"
    binary = generated / ("canvas-raster-lookup-check" + ("-index" if indexed else "-parent") + (".exe" if os.name == "nt" else ""))
    try:
        subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=rust,text=True,check=True)
        counts.append(int(subprocess.check_output([str(binary)],text=True).strip()))
    finally:
        binary.unlink(missing_ok=True)
assert counts[1] < counts[0]//8, counts
parsed=subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                      input=read_packet(name),text=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                      env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
assert parsed.returncode==0,parsed.stderr
print(f"{len(cases)} Rust/SQLite operations matched for both versions; 64 colliding IDs remained distinct")
print(f"Owner comparisons for 1,024 inserts and 1,024 reuses: {counts[0]} before, {counts[1]} indexed")
