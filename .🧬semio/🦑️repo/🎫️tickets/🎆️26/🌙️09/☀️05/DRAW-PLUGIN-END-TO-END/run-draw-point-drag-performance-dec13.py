from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
from textwrap import dedent
import subprocess
import sys
import sqlite3
import json

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
sparse_diff="--sparse-diff" in sys.argv
sparse_inverse=sparse_diff or "--sparse-inverse" in sys.argv
output=generated/("dsd" if sparse_diff else "dsi" if sparse_inverse else "dpv")
output.mkdir(exist_ok=True)
archive=generated/("draw-point-drag-sparse-diff-dec13.zip" if sparse_diff else "draw-point-drag-sparse-inverse-dec13.zip" if sparse_inverse else "draw-point-drag-performance-dec13.zip")
expected="dba9e8afaf12f5863389ae36a9a6307772987a90c046b633ff4cceb3ccc92bfd" if sparse_inverse else "d8b80f47a8fce06a98fd46640b3f9a1e432f1c196ec874758c41396e03528ee1"
if sparse_diff: expected="02860e25bd7a6723c9c6741c4250eae02cfadb02db70c4c2cdcdbf84c6228ee3"
assert sha256(archive.read_bytes()).hexdigest()==expected
with ZipFile(archive) as stage:
    authored={Path(name).parent.name:stage.read(name).decode() for name in stage.namelist()
              if name.startswith("tree/") and ("/📍️drag-path-points/" in name or "/🎯️tool-context/" in name)}
    if sparse_inverse:
        geometry,=(name for name in stage.namelist() if "/🧮️geometry/✏️editing/" in name)
        geometry=stage.read(geometry).decode()
        traits=geometry[geometry.index("pub trait PathGeometrySource"):geometry.index("#[derive(Clone, Debug, PartialEq")]
        helpers=geometry[geometry.index("fn path_point_masks("):]
        assert authored["↩️inverse"].count("semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_segment_edits")==1
        authored["↩️inverse"]=authored["↩️inverse"].replace("semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_segment_edits","crate::staged_geometry::translate_world_path_segment_edits")
    if sparse_diff:
        dependency="semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_segment_edits"
        assert authored["🔺️diff"].count(dependency)==1
        authored["🔺️diff"]=authored["🔺️diff"].replace(dependency,"crate::staged_geometry::translate_world_path_segment_edits")

mutation=authored["🦠️mutation"]
mutation=mutation[mutation.index("pub fn drag_path_points_layers"):mutation.index("//#endregion")]
delta=authored["🎯️tool-context"]
delta=delta[delta.index("pub(super) fn drawing_point_drag_delta"):delta.index("/// 🎚️ The world-space motion a drag")].replace("pub(super) fn","fn")
module=dedent("""
    pub mod mutation {
      pub use super::super::baseline::mutation::{DrawingPathPointTarget, DragPathPoints};
      use semio_s_artifact_draw_drawing_geometry::editing::PathPointRef;
      use semio_framework_value::paged::PagedUtf8;
      use semio_framework_value_persistent::list::PagedList;
      use std::collections::{BTreeMap,BTreeSet};
    """)+mutation+"\n}"
module+="\npub mod diff {\n"+authored["🔺️diff"]+"\n}\npub mod inverse {\n"+authored["↩️inverse"]+"\n}"
module=module.replace("pub(super)","pub(crate)")
test=(ticket/"draw-point-drag-performance-native-dec13.rs").read_text()
geometry_module=""
if sparse_inverse:
    geometry_module=("\nmod staged_geometry {\n"
        "use semio_s_artifact_draw_drawing_model::PathSegment;\n"
        "use semio_s_artifact_draw_drawing_geometry::{editing::{PathPoint,PathPointRef},inverse};\n"
        + traits + helpers.replace("super::inverse(", "inverse(") + "\n}")
(output/"t.rs").write_text(test+"\n"+delta+"\nmod staged {\n"+module+"\n}\n"+geometry_module)
fixture=ticket/"draw-drag-gesture-performance-cases-dec13.json"
with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE targets(position INTEGER, layer TEXT, segment INTEGER, point TEXT)")
    for case in json.loads(fixture.read_text())["targets"]:
        database.execute("DELETE FROM targets")
        database.executemany("INSERT INTO targets VALUES (?, ?, ?, ?)",((at,*value) for at,value in enumerate(case["targets"])))
        order=[row[0] for row in database.execute("SELECT layer FROM targets GROUP BY layer ORDER BY MIN(position)")]
        duplicate=bool(database.execute("SELECT 1 FROM targets GROUP BY layer, segment, point HAVING COUNT(*)>1 LIMIT 1").fetchone())
        assert (order,duplicate)==(case["order"],case["duplicate"]),case["name"]
print("Independent SQLite target order and duplicate cases passed",flush=True)
base_path=Path(".cache/b/r/m/u/l/p43afb/debug/build")
paths={}
args=[]
for source in (generated/"eo/compile.rsp",generated/"pc/semio_s_artifact_draw_drawing_scene_mounted.rsp"):
    flags=source.read_text().splitlines()
    for flag,value in zip(flags,flags[1:]):
        if flag=="-L" and value not in args: args.extend([flag,value])
        if flag=="--extern":
            name,delimiter,file=value.partition("=")
            if delimiter: paths[name]=Path(file)
keys="semio_os_kernel semio_framework_value semio_framework_value_persistent serde_json semio_s_artifact_draw_drawing_model semio_s_artifact_draw_drawing_mutations semio_s_artifact_draw_drawing_geometry semio_s_artifact_draw_drawing_diff semio_s_artifact_draw_drawing_transform".split()
for key in keys:
    path=paths.get(key)
    if path is None or not path.is_relative_to(base_path.resolve()):
        path,= (base_path/key.replace("_","-")).glob("*/out/lib"+key+"-*.rlib")
    for ext in (".rmeta",".rlib"):
        actual=path.with_suffix(ext)
        assert actual.is_file(),actual
        args.extend(["--extern",key+"="+str(actual.resolve())])
mode="--emit=metadata" if "--metadata" in sys.argv else "--emit=link"
binary=output/("t.rmeta" if mode.endswith("metadata") else "t")
args+=["--edition=2024","-A","warnings",mode,"-C","debuginfo=0","-C","opt-level=1","-o",str(binary),str(output/"t.rs")]
if mode.endswith("link") and sys.platform=="darwin": args.extend(["-C","link-arg=-Wl,-S,-x"])
response=output/"compile.rsp"
response.write_text("\n".join(args)+"\n")
try:
    subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True,timeout=140)
finally:
    for intermediate in output.glob("t.*.rcgu.o"): intermediate.unlink()
if mode.endswith("link"):
    subprocess.run([str(binary),str(fixture)],check=True,timeout=60)
