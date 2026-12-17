"""🧪 Run exact peer point preview tests with the real paged ID and drag target types."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
source = generated / "draw-editor-point-selection-integrated-dec13.zip"
with ZipFile(source) as archive:
    member, = [name for name in archive.namelist() if "/✏️editor/" in name and name.endswith("/🖼️canvas/🦀️.rs")]
canvas = Path(member.removeprefix("tree/"))
helper = (canvas.parent / "🎯️point-preview/🦀️.rs").resolve()
assert sha256(helper.read_bytes()).hexdigest() == "fc7db6bf742a366f77a161dbea01208d6ad7e662cb841e8402718818b307d2a5"
test_body = (canvas.parent / "🧪️tests/🎯️point-preview/🦀️.rs").read_bytes()
assert sha256(test_body).hexdigest() == "dbec83b53cc71905f0b14a21d9baed155d00a7b577ad88260d7b8edc61ee3830"
points = (canvas.parents[4] / "🕹️interaction/🎯️points/🦀️.rs").read_text()
types = points[points.index("#[derive(Clone,Debug,PartialEq)]"):points.index("pub fn point_slots")]
parsing = points[points.index("pub fn point_name"):points.index("pub fn point_id")]
assert sha256(parsing.encode()).hexdigest() == "79ef7a79629cbd4f6970489565f643a4a830fff36fcfce6a446d098b4b30c4e3"
out = generated / "epoint"
out.mkdir(exist_ok=True)
entry = out / "peer.rs"
entry.write_text("extern crate self as semio_s_artifact_draw_drawing_editor_interaction;\n"
    "pub mod points { use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;\n"
    + types + parsing + "\n}\n"
    + f"#[path={json.dumps(str(helper),ensure_ascii=False)}]\nmod point_preview;\n")
base = (generated / "eo/compile.rsp").read_text().splitlines()
args = ["--edition=2024","--test","-C","debuginfo=0","-C","strip=debuginfo",str(entry),"-o",str(out/"peer")]
for flag,value in zip(base,base[1:]):
    if flag == "-L":
        args.extend((flag,value))
    if flag == "--extern" and value.split("=")[0] in (
        "semio_s_artifact_draw_drawing_geometry","semio_s_artifact_draw_drawing_transform",
    ):
        name,file = value.split("=",1)
        file=Path(file)
        assert file.is_file() and file.with_suffix(".rlib").is_file(),file
        args.extend((flag,f"{name}={file}",flag,f"{name}={file.with_suffix('.rlib')}"))
response=out/"peer.rsp"
response.write_text("\n".join(args))
subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(response)],check=True)
subprocess.run([str(out/"peer")],check=True)
