"""📈 Compare a sparse physical ring with SQLite and measure native allocation size."""
from pathlib import Path
import csv, json, os, sqlite3, struct, subprocess, sys, tempfile
ticket=Path(__file__).resolve().parent
metrics=next(Path(sys.argv[1]).resolve().glob("🧰*/🔨*/🏃*process/🏗*build/📈*metrics"))
fixture=next(Path.cwd().glob("🧰*/🔨*/🏃*process/🏗*build/📈*metrics/🧪*tests/🧫*fixtures/🏅*golden/sparse-window.tsv"))
case={k:int(v) for k,v in next(csv.DictReader(fixture.open(),delimiter="\t")).items()}
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as directory, sqlite3.connect(":memory:") as sql:
    root=Path(directory)
    source=root/"probe.rs"
    source.write_text("""use std::alloc::{GlobalAlloc, Layout, System};use std::sync::atomic::{AtomicUsize,Ordering};
struct Observed;static MAX:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Observed{
 unsafe fn alloc(&self,l:Layout)->*mut u8 {MAX.fetch_max(l.size(),Ordering::Relaxed);unsafe{System.alloc(l)}}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
}
#[global_allocator] static ALLOC:Observed=Observed;
fn main(){let root=std::env::args_os().nth(1).unwrap();MAX.store(0,Ordering::Relaxed);
let s=metrics::read_series(std::path::Path::new(&root),0,1_000_000_000,None).unwrap();
let max=MAX.load(Ordering::Relaxed);println!("{max}");for p in &s.metrics[0].1 {println!("{} {}",p.start,p.sum);}}
""")
    lib=root/"libmetrics.rlib"; binary=root/"probe"
    subprocess.run([rustc,metrics/"🦀️.rs","--edition=2021","--crate-type=rlib","--crate-name=metrics","-O","-o",lib],check=True)
    subprocess.run([rustc,source,"--edition=2021","--extern","metrics="+str(lib),"-O","-o",binary],check=True)
    if len(sys.argv)>2:
        cancel=root/"cancel.rs"
        cancel.write_text("""use std::{cell::Cell,io::ErrorKind};
fn main(){let args=std::env::args_os().nth(1).unwrap();let calls=Cell::new(0);
let result=metrics::read_available_series_until(std::path::Path::new(&args),0,1_000_000_000,&["m".into()],&||{let n=calls.get();calls.set(n+1);n>=7});
assert!(matches!(result,Err(metrics::MetricsError::Io(e)) if e.kind()==ErrorKind::Interrupted));}
""")
        subprocess.run([rustc,cancel,"--edition=2021","--extern","metrics="+str(lib),"-o",root/"cancel"],check=True)
    db=sql.execute;db("create table points(st integer,val integer)")
    db("insert into points values(?,1),(?,2)",(case["firstMs"],case["lastMs"]))
    row_bytes=52; data=72; width=case["widthMs"]; buckets=case["buckets"]
    with (root/"t0.ring").open("wb") as file:
        header=bytearray(data); struct.pack_into("<4sHHIIIIII",header,0,b"SMRG",1,0,width,buckets,1,1,row_bytes,data);header[64]=ord("m")
        file.write(header);file.truncate(data+row_bytes*buckets)
        for start,value in db("select * from points"):
            file.seek(data+(start//width%buckets)*row_bytes)
            file.write(struct.pack("<QIddddQ",start,1,value,value,value,value,start))
    if len(sys.argv)>2: subprocess.run([root/"cancel",root],check=True)
    lines=subprocess.check_output([binary,root],text=True).splitlines()
    assert [tuple(map(int,row.split())) for row in lines[1:]]==list(db("select * from points order by st"))
    print(json.dumps({"maximumAllocation":int(lines[0]),"bound":case["maximumReadBuffer"],"points":len(lines)-1}),flush=True)
    assert int(lines[0])<=case["maximumReadBuffer"]
