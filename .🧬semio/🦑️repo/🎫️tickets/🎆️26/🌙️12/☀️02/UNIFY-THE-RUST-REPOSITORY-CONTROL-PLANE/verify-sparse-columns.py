"""📈 Compare a sparse multi-column ring to SQLite and measure peak live Rust allocations."""
from pathlib import Path
import csv, json, sqlite3, struct, subprocess, sys, tempfile
t=Path(__file__).resolve().parent
r=next(Path(sys.argv[1]).resolve().glob("🧰*/🔨*/🏃*process/🏗*build/📈*metrics"))
fixture=next(Path.cwd().glob("🧰*/🔨*/🏃*process/🏗*build/📈*metrics/🧪*tests/🧫*fixtures/🏅*golden/sparse-columns.tsv"))
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
case={k:int(v) for k,v in next(csv.DictReader(fixture.open(),delimiter="\t")).items()}
with tempfile.TemporaryDirectory(dir=t/"🗑️generated") as directory, sqlite3.connect(":memory:") as sql:
    root=Path(directory);unit=root/"probe.rs";lib=root/"libmetrics.rlib";binary=root/"probe"
    unit.write_text("""use std::alloc::{GlobalAlloc, Layout, System};use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
struct Observed;static LIVE:AtomicUsize=AtomicUsize::new(0);static PEAK:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Observed{
 unsafe fn alloc(&self,l:Layout)->*mut u8 {let p=unsafe{System.alloc(l)};if !p.is_null(){PEAK.fetch_max(LIVE.fetch_add(l.size(),Relaxed)+l.size(),Relaxed);}p}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){LIVE.fetch_sub(l.size(),Relaxed);unsafe{System.dealloc(p,l)}}
}
#[global_allocator] static ALLOC:Observed=Observed;
fn main(){let root=std::env::args_os().nth(1).unwrap();let base=LIVE.load(Relaxed);PEAK.store(base,Relaxed);
let s=metrics::read_series(std::path::Path::new(&root),0,1_000_000_000,None).unwrap();println!("{}",PEAK.load(Relaxed)-base);
for (name,points) in s.metrics{ for p in points {println!("{name} {} {}",p.start,p.sum);}}}
""")
    subprocess.run([rustc,r/"🦀️.rs","--edition=2021","--crate-type=rlib","--crate-name=metrics","-O","-o",lib],check=True)
    subprocess.run([rustc,unit,"--edition=2021","--extern","metrics="+str(lib),"-O","-o",binary],check=True)
    columns,rows,width=case["columns"],case["rows"],case["widthMs"]
    names=[f"m{c:02}" for c in range(columns)];ids="\n".join(names).encode();stride=16+36*columns;offset=64+len(ids)
    sql.execute("create table points(name text,t integer,value integer)")
    with (root/"t0.ring").open("wb") as file:
        header=bytearray(64);struct.pack_into("<4sHHIIIIII",header,0,b"SMRG",1,0,width,rows,columns,len(ids),stride,offset)
        struct.pack_into("<Q",header,40,rows*width);file.write(header+ids)
        for index in range(rows):
            step=index or rows; start=step*width; column=step%columns; value=step
            data=bytearray(stride);struct.pack_into("<Q",data,0,start);struct.pack_into("<Idddd",data,8+column*36,1,value,value,value,value);struct.pack_into("<Q",data,stride-8,start);file.write(data)
            sql.execute("insert into points values(?,?,?)",(names[column],start,value))
    lines=subprocess.check_output([binary,root],text=True).splitlines()
    assert lines[1:]==[f"{n} {s} {v}" for n,s,v in sql.execute("select * from points order by name,t")]
    print(json.dumps({"peakGrowthBytes":int(lines[0]),"bound":case["peakGrowthBytes"],"points":len(lines)-1}),flush=True)
    assert int(lines[0])<=case["peakGrowthBytes"]
