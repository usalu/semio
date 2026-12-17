"""🔍 Check the original source witness against a language-neutral geometry fixture."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
archive = generated / "wgpu-mounted-canvas-source-geometry-candidate-dec13.zip"
with ZipFile(archive) as source:
    names = source.namelist()
    def read(suffix):
        name, = (name for name in names if name.endswith(suffix))
        return source.read(name).decode()
    source_claim = read("📥️source-acquire/🦀️.rs").split("/// 🪪 Names the candidate", 1)[1]
    piece = source_claim[source_claim.index("#[derive"):source_claim.index("/// 📦 Carries")]

fixture = list(csv.DictReader((ticket / "canvas-mounted-source-geometry-dec13.csv").open()))
coordinates = [f"{kind}_{axis}" for kind in ("bounds", "clip") for axis in "xywh"]
identity = ["node", "document", "window_generation", "document_generation", "component_generation",
            "content_revision", "source_stamp", "tree_incarnation", "layout_epoch"]
fields = identity + coordinates
db = sqlite3.connect(":memory:")
sql = "select " + " and ".join("(case when ? = ? then ? else 0 end) = 0" for _ in fields)
cases = []
for row in fixture:
    case, changed, value, accepted = row.values()
    value = int(value)
    assert db.execute(sql, [part for field in fields for part in (field, changed, value)]).fetchone()[0] == int(accepted), case
    v = dict.fromkeys(fields, 0)
    if changed != "none":
        v[changed] = value
    document = "None" if v["document"] == (2**32-1) else f"Some({v['document']})"
    def rect(kind):
        return "Rect{" + ",".join(f"{axis}:f32::from_bits({v[f'{kind}_{axis}']})" for axis in "xywh") + "}"
    slot_values = [f"{name}:{v[name]}" for name in identity if name not in ("document", "window_generation", "document_generation")]
    slot_values += [f"document_id:{document}", f"rect:{rect('bounds')}", f"visible_rect:{rect('clip')}"]
    cases.append(
        f'assert_eq!(claim.matches_slot(&SceneSlot{{{",".join(slot_values)},marker:Default::default()}},'
        f'{v["window_generation"]},{v["document_generation"]}),{str(accepted == "1").lower()},"{case}");'
    )

program = """
mod semio_ui_arena { pub type NodeId = u64; }
mod ui_contract { pub type UiNodeId = u64; }
#[derive(Clone, Copy, Default)]
struct Rect { x: f32, y: f32, w: f32, h: f32 }
#[derive(Default)]
struct SceneSlot<'a> {
  node:u64, document_id:Option<u64>, component_generation:u64, content_revision:u64,
  source_stamp:u64, tree_incarnation:u64, layout_epoch:u64, rect:Rect, visible_rect:Rect,
  marker:std::marker::PhantomData<&'a ()>,
}
""" + piece + """
fn main() {
    let baseline = SceneSlot{document_id:Some(0),..Default::default()};
    let claim = CanvasMountedSourceClaim::from_slot(&baseline,0,0).unwrap();
    assert!(claim.matches_geometry(baseline.rect, baseline.visible_rect));
    assert!(!claim.matches_geometry(baseline.rect, Rect{x:-0.0,..Default::default()}));
""" + "\n".join(cases) + "\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = generated / ("canvas-mounted-source-geometry-dec13" + (".exe" if os.name == "nt" else ""))
try:
    subprocess.run([rustc, "--edition=2021", "-o", str(binary), "-"], input=program, text=True, check=True)
    subprocess.run([str(binary)], check=True)
finally:
    binary.unlink(missing_ok=True)

for name in (x for x in names if x.endswith(".rs")):
    with ZipFile(archive) as source:
        result = subprocess.run([rustc, "--edition=2021", "--crate-type=lib", "-Zunpretty=ast-tree", "-"],
                                input=source.read(name), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                env={**os.environ, "RUSTC_BOOTSTRAP": "1"})
    assert result.returncode == 0, (name,result.stderr.decode())
print(f"{len(fixture)} Rust/SQLite vectors matched, {sum(x.endswith('.rs') for x in names)} Rust files parsed")
