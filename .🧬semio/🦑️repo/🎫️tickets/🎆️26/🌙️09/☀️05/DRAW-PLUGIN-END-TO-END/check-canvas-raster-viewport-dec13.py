"""🔬 Compare staged raster coverage with independently projected SQLite corners."""
import csv
import math
import os
from pathlib import Path
import random
import re
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-viewport-dec13"
baseline = "--baseline" in sys.argv
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return source.read(path).decode()
    types = read("🧱️instance-records-and-clip/🦀️.rs")
    delegate = read("🖍️draw-scalar-encoding-and-raster-delegates/🦀️.rs")
    pipeline = read("🧱️pipeline-state-and-world-passes/🦀️.rs")
    method = types[types.index("    pub fn raster_may_cover("):types.index("    fn affine(mut self")]
    axis = types[types.index("fn raster_axis_may_cover("):types.index("pub struct VectorVertex")].split("#[repr(C)]")[0]
    consts = "\n".join(re.findall(r"^pub const KIND_(?:AFFINE_)?RASTER.*$", types, re.MULTILINE))
    clip_type = types[types.index("pub struct ScissorRect"):types.index("impl ScissorRect")]
    assert "pub fn physical_scissor(&self" in pipeline
    if not baseline:
        guard_at = delegate.index("!instance.raster_may_cover(")
        assert delegate.index("prepared raster scalar cursor was stale") < guard_at < delegate.index('label: Some("prepared_raster_scalar")')
    else:
        with ZipFile(generated / "wgpu-mounted-canvas-empty-raster-scissor-dec13.zip") as original:
            assert b"raster_may_cover" not in original.read(next(n for n in original.namelist() if "draw-scalar-encoding-and-raster-delegates" in n))
        method = "fn raster_may_cover(&self, _:ScissorRect,_:[f32;2],_:[u32;2])->bool { true }"
        axis = ""

db = sqlite3.connect(":memory:")
query = """
with corner(a,b) as (values(0,0),(1,0),(0,1),(1,1)),
projected(x,y) as (select (:x+a*:hx+b*:vx)*:tw/:lw, (:y+a*:hy+b*:vy)*:th/:lh from corner)
select max(x)>=:sx and min(x)<=:sx+:sw and max(y)>=:sy and min(y)<=:sy+:sh from projected
"""
def oracle(kind, rect, edge, logical, target, clip):
    x,y,w,h = rect
    dx,dy = edge
    lw,lh = logical
    tw,th = target
    sx,sy,sw,sh = clip
    if sw == 0 or sh == 0:
        return False
    if kind not in (5,11) or not all(map(math.isfinite, (*rect,*edge,*logical))) or min(logical) <= 0 or sx+sw>tw or sy+sh>th:
        return True
    hx,hy,vx,vy = (w,h,dx,dy) if kind==11 else (w,0,0,h)
    cover, = db.execute(query, locals()).fetchone()
    return bool(cover)

def literal(value):
    return "f32::NAN" if math.isnan(value) else repr(float(value))
def array(values):
    return "[" + ",".join(literal(value) for value in values) + "]"
def rust_case(name, kind, rect, edge, logical, target, clip, expected, strict):
    x,y,w,h = clip
    instance = f"UiInstance{{rect:{array(rect)},params:{array((*edge,kind,0))}}}"
    scissor = f"ScissorRect{{x:{x},y:{y},w:{w},h:{h}}}"
    call = f"{instance}.raster_may_cover({scissor},{array(logical)},[{target[0]},{target[1]}])"
    return f'assert_eq!({call},{str(expected).lower()},{name!r});'.replace("'", '"') if strict else f'assert!({call},"{name}");'

cases = []
with (ticket / "canvas-raster-viewport-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
for row in rows:
    case = row["case"]
    kind = int(row["kind"])
    rect = [float(row[key]) for key in ("x","y","w","h")]
    edge = [float(row[key]) for key in ("dx","dy")]
    logical = [float(row[key]) for key in ("lw","lh")]
    target = [int(row[key]) for key in ("tw","th")]
    clip = [int(row[key]) for key in ("sx","sy","sw","sh")]
    keep = bool(int(row["keep"]))
    exact = oracle(kind, rect, edge, logical, target, clip)
    assert exact == keep or (keep and case == "retain uncertain cancellation"), (case, exact)
    cases.append(rust_case(case, kind, rect, edge, logical, target, clip, keep, True))
randomizer = random.Random(460131)
for case in range(600):
    kind = randomizer.choice((5,11))
    rect = [randomizer.uniform(-400,600) for _ in range(4)]
    edge = [randomizer.uniform(-400,400) for _ in range(2)]
    logical = [randomizer.uniform(150,490) for _ in range(2)]
    target = [randomizer.randrange(161,1100) for _ in range(2)]
    clip = [randomizer.randrange(0,130),randomizer.randrange(0,130),20,20]
    if oracle(kind,rect,edge,logical,target,clip):
        cases.append(rust_case(f"SQLite visible #{case}",kind,rect,edge,logical,target,clip,True,False))

rust = consts + "\n" + clip_type + "\nstruct UiInstance { rect:[f32;4], params:[f32;4] }\nimpl UiInstance {\n" + method + "}\n" + axis + "\nfn main(){\n" + "\n".join(cases) + "\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-raster-viewport-check" + suffix)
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
        assert result.returncode == 0, (path, result.stderr.decode())
print(f"{len(rows)} exact Rust/SQLite vectors, {len(cases)-len(rows)} additional SQLite-visible vectors, {len(rust_sources)} Rust sources parsed")
