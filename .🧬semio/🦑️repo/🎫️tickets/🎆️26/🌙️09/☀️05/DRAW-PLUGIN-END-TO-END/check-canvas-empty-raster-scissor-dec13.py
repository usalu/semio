"""🔍 Check raster admission under nested clipping with Rust source and a SQLite oracle."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
baseline = "--baseline" in sys.argv
name = "wgpu-mounted-canvas-present-gate-custody-dec13" if baseline else "wgpu-mounted-canvas-empty-raster-scissor-dec13"
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return source.read(path).decode()
    draw = read("🖊️draw-list-queries-and-push/🦀️.rs")
    node = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    shapes = read("🔷️shape-fills-and-render/🦀️.rs")
    source_filter = 'src.starts_with("data:")' if baseline else 'src.starts_with("data:") && !ctx.draw.has_empty_scissor()'
    assert node.count(f".filter(|src| {source_filter})")==1
    assert shapes.count(f".filter(|src| {source_filter})")==2
    method = ""
    if not baseline:
        start = draw.index("    pub fn has_empty_scissor(")
        method = draw[start:draw.index("\n    pub fn push_scissor(",start)]

with (ticket / "canvas-empty-raster-scissor-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
cases = []
for r in rows:
    case,*values = r.values()
    source,present,width,height,queued = map(int,values)
    expected, = db.execute("select ?=1 and (not ? or (?*?)>0)",(source,present,width,height)).fetchone()
    assert expected==queued,case
    args=",".join(str(v) for v in (source,present,width,height))
    cases.append(f'assert_eq!(observe([{args}]),{str(bool(queued)).lower()},"{case}");')

rust = """
struct Clip{w:u32,h:u32}
struct DrawList{scissor_stack:Vec<Clip>}
impl DrawList{
""" + method + """
}
struct Context{draw:DrawList}
fn observe([source,present,w,h]:[u32;4])->bool{
    let mut stack=vec![];
    if present!=0{
        stack.push(Clip{w:1000,h:1000});
        stack.push(Clip{w,h});
    }
    let ctx=Context{draw:DrawList{scissor_stack:stack}};
    let source=[None,Some("data:fixture"),Some("other")][source as usize];
    source.filter(|src| """ + source_filter + """).is_some()
}
fn main(){
""" + "\n".join(cases)+"\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-empty-raster-scissor-check" + suffix)
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=rust,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)

rust_sources = [path for path in names if path.endswith(".rs")]
with ZipFile(generated / (name + ".zip")) as source:
    for path in rust_sources:
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=source.read(path),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(path,result.stderr.decode())
print(f"{len(rows)} Rust/SQLite vectors matched, {len(rust_sources)} Rust sources parsed")
