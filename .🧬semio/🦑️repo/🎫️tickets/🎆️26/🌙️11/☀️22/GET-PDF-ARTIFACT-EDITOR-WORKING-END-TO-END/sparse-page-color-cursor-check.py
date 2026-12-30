from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
page = Path(sys.argv[1])
raster = (page / "🖼️page-picture/🦀️.rs").read_text()
blend = re.search(r"^impl BlendSpan \{[\s\S]+?^\}", raster, re.M)[0]
prelude = r'''
struct Picture{width:usize,pixels:Vec<[f64;3]>}
struct BlendSpan{next:usize}
struct Mask{left:usize,top:usize,width:usize,height:usize,values:Vec<f64>}
impl Mask {
    fn len(&self)->usize { self.values.len() }
    fn at_local(&self,x:usize,y:usize)->f64 {self.values[y*self.width+x]}
    fn at(&self,x:usize,y:usize)->f64 {
        match (x.checked_sub(self.left), y.checked_sub(self.top)) {
            (Some(column),Some(row)) if column<self.width&&row<self.height=>self.at_local(column,row),
            _=>0.0,
        }
    }
}
'''
with sqlite3.connect(":memory:") as db:
    result = db.execute("select 1.0+(0.25-1.0)*0.5,1.0+(0.5-1.0)*0.5,1.0+(0.0-1.0)*0.5").fetchone()
unit = "\n".join([prelude,blend,*[(ticket/name).read_text() for name in ("sparse-page-color.rs","sparse-page-color-cursor.rs","sparse-page-color-cursor-driver.rs")]])
unit = unit.replace("EXPECTED", "["+",".join(map(str,result))+"]")
with tempfile.TemporaryDirectory(prefix="sparse-cursor-",dir=ticket/"🗑️generated") as d:
    work = Path(d)
    source = work / "canvas.rs"
    source.write_text(unit)
    out = work / ("canvas.exe" if sys.platform=="win32" else "canvas")
    rustc = ["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(source)]
    subprocess.run(rustc+["-O","-o",str(out)],check=True)
    subprocess.run([str(out)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"canvas.rmeta")],check=True)
print("28 split sparse layers match mounted dense colors bitwise; SQLite sample and exact one-short index/tile resume passed")
