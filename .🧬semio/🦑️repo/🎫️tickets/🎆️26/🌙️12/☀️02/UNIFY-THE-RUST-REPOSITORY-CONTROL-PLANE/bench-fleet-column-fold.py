"""⏱ Benchmark the current native column fold on an ordered ring series."""
from pathlib import Path
import subprocess
t = Path(__file__).resolve().parent
out = t / "🗑️generated/routes/column-fold"
out.mkdir(exist_ok=True)
store, = Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/📊*fleet/📂*store/🦀*.rs")
s = store.read_text()
def definition(name):
    start = s.index(name)
    return s[start:s.index("\n}", start)+2]
main = """
type Point = [f64;6];
fn round(v:f64)->f64 { (v*100.0).round()/100.0 }
fn main() {
    let rows:Vec<_>=(0..4000).map(|i|Bucket{start:i*1000,width:1000,tier:0,min:2.,max:4.,mean:3.,last:3.}).collect();
    for _ in 0..3 {
        let start=std::time::Instant::now();
        for _ in 0..50 { std::hint::black_box(fold_columns(std::hint::black_box(&rows),0,4_000_000,192)); }
        println!("{}",start.elapsed().as_micros());
    }
}
"""
src = out / "main.rs"
src.write_text(definition("pub struct Bucket")+definition("pub fn fold_columns")+main)
subprocess.run(["rustc","-O",str(src),"-o",str(out/"measure")],check=True)
subprocess.run([out/"measure"],check=True)
