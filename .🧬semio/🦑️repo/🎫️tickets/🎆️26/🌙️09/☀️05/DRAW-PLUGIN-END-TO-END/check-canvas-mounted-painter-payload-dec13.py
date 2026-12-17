
"""🧪 Exercise actual grouped payload and hit storage with bounded painter and GPU doubles."""
from hashlib import sha256
import json,re,sqlite3
from pathlib import Path
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-mounted-painter-payload-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
for p,guard in manifest["bases"].items():
    assert sha256(Path(p).read_bytes()).hexdigest()==guard,p
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
host,=[src for path,src in sources.items() if "/🖱️scene-interaction/" in path]
aggregate=host.split("mod canvas_mounted_frame_effects {\n",1)[1].rsplit("\n}\npub use canvas_mounted_frame_effects::",1)[0]
with ZipFile(generated/"wgpu-canvas-staged-hit-custody-dec13.zip") as z:
    input_path,=[p for p in z.namelist() if "/📥️input/🦀️.rs" in p]
    src=z.read(input_path).decode()
    effects_path,=[p for p in z.namelist() if "/🎁️frame-output/" in p]
    effects=z.read(effects_path).decode()
registry=src[src.index("pub struct HitRegistry<E> {"):src.index("pub struct InputState<E> {")]
target=src[src.index("#[derive(Clone, Debug)]\npub struct HitTarget<E> {"):src.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum DragAxis")]
capacity=re.search(r"^const HIT_TARGET_CAPACITY:.*;$",src,re.M)[0]
geometry=Path("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎭️theme/📐️geometry/🦀️.rs").read_text()
slots="""
use super::*;
pub struct SceneSlot<'tree> { pub node: usize, pub document_id: Option<u64>, pub key: &'tree String, pub component_generation: u64, pub rect: Rect, pub content: SlotContent<'tree> }
pub enum SlotContent<'tree> { Scene(&'tree SceneNode), Image }
#[derive(Default)]
pub struct ScenePaintCursor(usize);
impl ScenePaintCursor {
    pub fn advance_item(&mut self) -> Result<(), ()> { self.0 += 1; Ok(()) }
    pub fn finish(&mut self) -> ScenePaintStep { self.0 = 0; ScenePaintStep::Complete }
}
pub enum ScenePaintStep { Pending, Complete, Fault }
"""
source=("pub mod geometry {\n"+geometry+"\n}\n"+registry+target+capacity+"\nmod canvas {\n"+aggregate+"\n}\n"
    +"pub mod scene_slots {\n"+slots+effects.replace("\nuse semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};","").replace("//! 🎁 Owns host paint effects until a retained frame can transfer them.","")+"\n}\n"
    +(ticket/"check-canvas-mounted-painter-payload-dec13.rs").read_text())
binary=generated/("mounted-painter.exe" if sys.platform=="win32" else "mounted-painter")
try:
    sp.run(rust+["--test","-A","dead_code","-","-o",str(binary)],input=source,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
