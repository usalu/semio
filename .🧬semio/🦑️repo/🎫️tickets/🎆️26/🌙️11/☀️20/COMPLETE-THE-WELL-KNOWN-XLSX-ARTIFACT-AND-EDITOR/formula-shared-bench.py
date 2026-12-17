"""⏱️ Benchmark the original and staged synchronous grammar."""
from pathlib import Path
import subprocess
import sys
ticket=Path(__file__).parent
gen=ticket / "🗑️generated" / "formula-shared-law"
harness=(gen / "law.rs").read_text()
prefix=harness[:harness.index("fn check(")]
if len(sys.argv) > 1:
    prefix=prefix.replace("formula-shared/root.rs", "formula-shared-" + (sys.argv[1] if sys.argv[1] in ("fused", "batch", "batch-token") else "opt") + "/root.rs")
source=prefix+r"""
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::hint::black_box;
use std::time::Instant;
struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { ALLOCS.fetch_add(1, Ordering::Relaxed); System.alloc(layout) }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { System.dealloc(ptr, layout) }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 { ALLOCS.fetch_add(1, Ordering::Relaxed); System.realloc(ptr, layout, size) }
}
#[global_allocator] static ALLOCATOR: Counting = Counting;
fn preallocated(s: &str, r:i64, c:i64) -> String {
    let mut cursor = candidate::FormulaScalars::default();
    let mut out = String::with_capacity(s.len());
    loop { match cursor.advance(s,r,c).unwrap() { candidate::ScalarStep::Progress => (), candidate::ScalarStep::Scalar(x) => out.push(x), candidate::ScalarStep::Complete => return out } }
}
fn measure(name:&str, text:&str, iterations:usize, f:fn(&str,i64,i64)->String) {
    for _ in 0..100 { black_box(f(black_box(text),1,1)); }
    ALLOCS.store(0,Ordering::Relaxed); let begin=Instant::now();
    for _ in 0..iterations { black_box(f(black_box(text),1,1)); }
    let elapsed=begin.elapsed(); let allocs=ALLOCS.load(Ordering::Relaxed);
    println!("{} ns/op={:.1} allocs/op={:.2}",name,elapsed.as_nanos() as f64/iterations as f64,allocs as f64/iterations as f64);
}
fn main() {
    let long = (0..60).map(|i| format!("SUM(A{}:$B${})+\"literal text\"+",i+1,i+5)).collect::<String>();
    let cases=[("short","=A1+B2",60000),("mixed","=SUM(A1:B2)+$C$3+D$4+$E5+\"quoted A1\"+Sheet1!B2",30000),("long",long.as_str(),1000)];
    for (name,text,n) in cases { for _ in 0..3 {
       measure(&format!("{} baseline",name),text,n,baseline::translate_formula);
       measure(&format!("{} stage",name),text,n,candidate::translate_formula);
       measure(&format!("{} preallocated",name),text,n,preallocated);
    } }
}
"""
p=gen / "bench.rs"; p.write_text(source)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*"))/"bin"/"rustc"
binary=gen / "bench"
subprocess.run([str(rustc),"--edition=2021","-O","-Awarnings",str(p),"-o",str(binary)],check=True)
subprocess.run(["repo","tools","exec","--light","python3","--","-c","import subprocess,sys;sys.exit(subprocess.run([sys.argv[1]]).returncode)",str(binary)],check=True)
