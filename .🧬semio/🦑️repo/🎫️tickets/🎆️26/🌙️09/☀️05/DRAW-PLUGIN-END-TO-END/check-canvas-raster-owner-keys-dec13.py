"""🧪 Exercise both raster queue key owners against the same independent tuple encoding."""
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-owner-keys-dec13"
baseline = "--baseline" in sys.argv
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return source.read(path).decode()
    packets = read("🪣️packet-image-and-blend/🦀️.rs")
    images = read("🖼️scene-nodes-and-image-upload/🦀️.rs")
    start = packets.index("pub(super) fn canvas_raster_key(")
    end = packets.index("\n}",start)+2
    key = packets[start:end].removeprefix("pub(super) ")
    collect = packets[packets.index("pub fn collect("):packets.index("pub fn restore_next_owned(")]
    assert collect.count('canvas_raster_key("canvas-image:", surface_id, layer_id)')==1
    assert collect.count('canvas_raster_key("canvas-asset:", surface, asset)')==1
    queue = images[images.index("pub fn queue_canvas_image_upload_with("):]
    assert queue.index('canvas_raster_key("canvas-image:", surface_id, layer_id)') < queue.index("PreparedRasterReservation::try_reserve_source(key,")
    if baseline:
        with ZipFile(generated / "wgpu-mounted-canvas-raster-admission-viewport-dec13.zip") as old:
            assert b'format!("canvas-image:{surface_id}:{layer_id}")' in old.read(next(n for n in old.namelist() if "scene-nodes-and-image-upload/" in n))
        key = """fn canvas_raster_key(prefix:&str,surface:&str,item:&str)->Result<String,()>{
            Ok(if prefix=="canvas-image:" {format!("{prefix}{surface}:{item}")} else {format!("{prefix}{}:{surface}{item}",surface.len())})
        }"""

def literal(value):
    return json.dumps(value,ensure_ascii=False)

rows = json.loads((ticket/"canvas-raster-owner-keys-dec13.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table owners (kind text, surface text, item text, key text unique, primary key (kind,surface,item))")
cases = []
for kind,surface,item,expected in rows:
    query = "select printf('canvas-%s:%d:%s%s',?,length(cast(? as blob)),?,?)"
    actual, = db.execute(query,(kind,surface,surface,item)).fetchone()
    assert actual==expected
    db.execute("insert into owners values (?,?,?,?) on conflict(kind,surface,item) do nothing",(kind,surface,item,expected))
    args = ",".join(map(literal,("canvas-"+kind+":",surface,item)))
    cases.append(f'let k=canvas_raster_key({args}).unwrap(); assert_eq!(k,{literal(expected)}); owners.insert(k,({args}));')
unique, = db.execute("select count(*) from owners").fetchone()
rust = key + f"\nfn main() {{ let mut owners=std::collections::BTreeMap::new();\n" + "\n".join(cases) + f'\nassert_eq!(owners.len(), {unique});\n}}'
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-raster-owner-keys-check" + suffix)
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=rust,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)
with ZipFile(generated / (name + ".zip")) as source:
    for name in (n for n in names if any(part in n for part in ("scene-nodes-and-image-upload/","packet-image-and-blend/")) and n.endswith(".rs")):
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=source.read(name),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(name,result.stderr.decode())
print(f"{len(rows)} matching Rust/SQLite vectors, {unique} distinct owner tuples, and both production callers parsed")
