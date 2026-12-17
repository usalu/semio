"""📏 Verify pre-upload raster decisions and call-site ordering against SQLite."""
import csv
import os
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = next((arg.split("=", 1)[1] for arg in sys.argv[1:] if arg.startswith("--stage=")), "wgpu-mounted-canvas-raster-admission-viewport-dec13")
baseline = "--baseline" in sys.argv
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return source.read(path).decode()
    types = read("🧱️instance-records-and-clip/🦀️.rs")
    draw = read("🖊️draw-list-queries-and-push/🦀️.rs")
    scene = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    shapes = read("🔷️shape-fills-and-render/🦀️.rs")
    pipeline = read("🧱️pipeline-state-and-world-passes/🦀️.rs")
    assert scene.index("raster_may_request(rect, Some(matrix))") < scene.index("requests.collect_asset(")
    assert scene.index("raster_may_request(rect, Some(matrix))") < scene.index("queue_canvas_image_upload(&scene.host_id")
    for segment in shapes.split('if layer.kind == "image" && layer.data_url.is_some() {')[1:]:
        assert segment.index("raster_may_request(rect, None)") < min(
            segment.index("push_raster_quad("),
            segment.index("queue_canvas_image_upload(") if "queue_canvas_image_upload(" in segment else segment.index("requests.collect("),
        )
    assert shapes.count("raster_may_request(rect, None)") == 2
    assert "scissor.to_physical(scale)" in pipeline
    request = draw[draw.index("    pub fn has_empty_scissor("):draw.index("    pub fn push_scissor(")]
    if baseline:
        request = request.split("    /// 🖼️ Checks image coverage")[0] + "fn raster_may_request(&self,_:[f32;4],_:Option<[f32;6]>)->bool{!self.has_empty_scissor()}"
    methods = types[types.index("    pub fn raster("):types.index("#[repr(C)]", types.index("fn raster_axis_may_cover("))]
    start = methods.index("    /// 🔤️")
    end = methods.index("    /// 📷️", start)
    methods = methods[:start] + methods[end:]
    consts = "\n".join(re.findall(r"^pub const KIND_(?:AFFINE_)?RASTER.*$", types, re.MULTILINE))
    clips = types[types.index("pub struct ScissorRect"):types.index("pub struct ClipRegion")]
    clips = clips[:clips.rfind("#[derive(")]
    clips = clips[:clips.index("    pub fn from_rect(")] + clips[clips.index("    pub fn intersect("):]

db = sqlite3.connect(":memory:")
query = """
with corner(a,b) as (values(0,0),(1,0),(0,1),(1,1)),
geometry(x,y) as (select :x+:w*a,:y+:h*b from corner),
projected(x,y) as (
select (case when :affine then :a*x+:c*y+:e else x end)*:tw/:lw,
       (case when :affine then :b*x+:d*y+:f else y end)*:th/:lh from geometry
),
scissor(x,y,w,h) as (
select cast(:sx*:dpr as integer), cast(:sy*:dpr as integer),
       max(1,round((min(:sx+:sw,cast(:lw as integer))-:sx)*:dpr)),
       max(1,round((min(:sy+:sh,cast(:lh as integer))-:sy)*:dpr))
),
clip(x,y,w,h) as (
select x,y,w,h from scissor where :has_clip and not :bands union all
select 0,0,:tw,:th where not :has_clip or :bands
)
select case when :has_clip and min(:sw,:sh)=0 then 0
            when not :authority then 1
            when clip.x+clip.w>:tw or clip.y+clip.h>:th then 1
            else max(projected.x)>=clip.x and min(projected.x)<=clip.x+clip.w
             and max(projected.y)>=clip.y and min(projected.y)<=clip.y+clip.h end
from clip cross join projected
"""
def array(values):
    return "[" + ",".join(repr(float(value)) for value in values) + "]"

with (ticket / "canvas-raster-admission-viewport-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
cases = []
for row in rows:
    case = row.pop("case")
    values = {key:float(value) for key,value in row.items()}
    oracle, = db.execute(query, values).fetchone()
    keep = bool(int(row["keep"]))
    assert bool(oracle) == keep,(case,oracle)
    def integer(key):
        return int(values[key])
    physical = f"[{integer('tw')},{integer('th')}]"
    logical = array([values["lw"],values["lh"]]) + "_INTO_BITS"
    dpr = repr(values["dpr"])+"f32.to_bits()"
    viewport = f"Some(DrawRasterViewport{{physical:{physical},logical_bits:{logical},scale_bits:{dpr}}})" if values["authority"] else "None"
    clip = ("vec![ScissorRect{x:%d,y:%d,w:%d,h:%d}]" % tuple(integer(key) for key in ("sx","sy","sw","sh"))) if values["has_clip"] else "vec![]"
    bands = "vec![()]" if values["bands"] else "vec![]"
    rect = array([values[key] for key in ("x","y","w","h")])
    matrix = "Some("+array([values[key] for key in ("a","b","c","d","e","f")])+")" if values["affine"] else "None"
    cases.append(f'let d=DrawList{{vp:{viewport},scissor_stack:{clip},clip_stack:{bands}}}; assert_eq!(d.raster_may_request({rect},{matrix}),{str(keep).lower()},"{case}");'.replace("_INTO_BITS", ".map(f32::to_bits)"))

rust = (
    consts + "\n" + clips + "\nstruct UiInstance { rect:[f32;4],color:[f32;4],params:[f32;4],uv_rect:[f32;4],clip_ellipse:[f32;4] }\n"
    + "impl UiInstance {" + methods
    + "#[derive(Clone,Copy)] struct DrawRasterViewport{physical:[u32;2],logical_bits:[u32;2],scale_bits:u32}\n"
    + "struct DrawList{vp:Option<DrawRasterViewport>,scissor_stack:Vec<ScissorRect>,clip_stack:Vec<()>}\n"
    + "impl DrawList{ fn raster_viewport(&self)->Option<DrawRasterViewport>{self.vp}\n"
    + request + "}\nfn main(){\n" + "\n".join(cases) + "\n}"
)
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-raster-admission-viewport-check" + suffix)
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
print(f"{len(rows)} matching Rust/SQLite vectors, {len(rust_sources)} Rust sources parsed")
