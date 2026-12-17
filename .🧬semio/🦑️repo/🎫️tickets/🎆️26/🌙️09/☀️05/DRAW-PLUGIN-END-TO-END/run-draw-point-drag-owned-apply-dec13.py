"""🧪 Compare exact cached native owner bodies and verify allocation transfer."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import subprocess
import sys

ticket=Path(__file__).parent.resolve()
generated=ticket/"🗑️generated"
output=generated/"doa"
output.mkdir(exist_ok=True)
stage=generated/"draw-point-drag-owned-apply-dec13.zip"
peer=generated/"draw-point-drag-owned-apply-peer-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest()=="bb3db13d6fc885776a20804b653f24a7c4a8e93d1c006dc9729170bf0b7922cd"
assert sha256(peer.read_bytes()).hexdigest()=="a21487ec751df0d543c2f948e4a0b8fc54315bc0c90f937e61958fe62f11f3b1"
with ZipFile(stage) as archive:
    owner,=(name for name in archive.namelist() if name.endswith("/🧩️mutation-candidate/🦀️.rs"))
    candidate=archive.read(owner)
with ZipFile(peer) as archive:
    digest="4a8253ae00f4cbc1bd6af4767a366e41b4288945fc7e0ff062ba85e580daca37"
    baseline=archive.read("peer/"+digest)
    assert sha256(baseline).hexdigest()==digest

test=(ticket/"draw-point-drag-owned-apply-native-dec13.rs").read_text()
staged_diff="--staged-diff" in sys.argv
if staged_diff:
    with ZipFile(stage) as archive:
        def body_for(fragment):
            path,=(path for path in archive.namelist() if path.startswith("tree/") and fragment in path)
            return archive.read(path).decode()

        mutation=body_for("/📍️drag-path-points/🦠️mutation/")
        mutation=mutation[mutation.index("pub fn drag_path_points_layers"):mutation.index("//#endregion")]
        diff=body_for("/📍️drag-path-points/🔺️diff/").replace(
            "semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_segment_edits",
            "crate::staged_geometry::translate_world_path_segment_edits")
        geometry=body_for("/🧮️geometry/✏️editing/")
        traits=geometry[geometry.index("pub trait PathGeometrySource"):geometry.index("#[derive(Clone, Debug, PartialEq")]
        helpers=geometry[geometry.index("fn path_point_masks("):].replace("super::inverse(", "inverse(")
    test+="""
mod staged_geometry {
    use semio_s_artifact_draw_drawing_model::PathSegment;
    use semio_s_artifact_draw_drawing_geometry::{editing::{PathPoint,PathPointRef},inverse};
"""+traits+helpers+"\n}\n"
    test+="""
mod staged {
    pub mod mutation {
        pub use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::{DrawingPathPointTarget, DragPathPoints};
        use semio_s_artifact_draw_drawing_geometry::editing::PathPointRef;
        use semio_framework_value::paged::PagedUtf8;
        use semio_framework_value_persistent::list::PagedList;
        use std::collections::{BTreeMap,BTreeSet};
"""+mutation+"\n}\npub mod diff {\n"+diff+"\n}\n}\n"

for name,body in (("Baseline",baseline),("Candidate",candidate)):
    text=body.decode()
    begin=text.index("    pub fn apply_selection_transform(")
    end=text.index("\n    pub fn parent(",begin)
    method=text[begin:end]
    if name=="Candidate" and staged_diff:
        cold="let outcome = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, source);"
        assert method.count(cold)==1
        method=method.replace(cold,"""let outcome = match mutation {
            DrawingMutation::DragPathPoints(payload) => staged::diff::diff(payload, source),
            _ => <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, source),
        };""")

    marker="        let mut retired:"
    assert method.count(marker)==1
    method=method.replace(marker,"""        self.admitted=outcome.diff().layers.as_ref()
            .and_then(|delta|delta.modified.first())
            .and_then(|entry|entry.patch.path_segments.as_ref())
            .and_then(|segments|segments.get(0))
            .map(|first|first as *const _ as usize);
"""+marker)
    test+="\nimpl "+name+" {\n"+method+"}\n"
(output/"t.rs").write_text(test)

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
keys="semio_os_kernel semio_framework_value_persistent semio_s_artifact_draw_drawing_model semio_s_artifact_draw_drawing_mutations semio_s_artifact_draw_drawing_transform semio_s_artifact_draw_drawing_geometry".split()
if staged_diff: keys.extend(["semio_framework_value","semio_s_artifact_draw_drawing_diff"])
for key in keys:
    path=paths.get(key)
    if path is None or not path.is_relative_to(base_path.resolve()):
        path,= (base_path/key.replace("_","-")).glob("*/out/lib"+key+"-*.rlib")
    for ext in (".rmeta",".rlib"):
        actual=path.with_suffix(ext)
        assert actual.is_file(),actual
        args.extend(["--extern",key+"="+str(actual.resolve())])
binary=output/"t"
args+=["--edition=2024","-A","warnings","--emit=link","-C","debuginfo=0","-C","opt-level=1","-o",str(binary),str(output/"t.rs")]
if sys.platform=="darwin": args.extend(["-C","link-arg=-Wl,-S,-x"])
response=output/"compile.rsp"
response.write_text("\n".join(args)+"\n")
try:
    subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True,timeout=140)
finally:
    for intermediate in output.glob("t.*.rcgu.o"): intermediate.unlink()
subprocess.run([str(binary)],check=True,timeout=60)
