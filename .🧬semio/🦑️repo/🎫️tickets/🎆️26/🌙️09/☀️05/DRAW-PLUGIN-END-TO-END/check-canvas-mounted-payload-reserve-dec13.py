
"""🧪 Exercise actual grouped payload and hit storage with bounded painter and GPU doubles."""
from hashlib import sha256
import json,re,sqlite3
from pathlib import Path
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-payload-reservation-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
with ZipFile(generated/"wgpu-canvas-prepaint-original-loan-dec13.zip") as z:
    ancestor=json.loads(z.read("stage.json"))
    path,=sources
    assert manifest["bases"][path]==ancestor["bases"][path]
    assert sha256(z.read("tree/"+path)).hexdigest()==manifest["dependencies"][path]["sha256"]
with ZipFile(generated/"wgpu-canvas-mounted-payload-install-dec13.zip") as z:
    effect_path,=[n for n in z.namelist() if n.endswith("🎁️frame-output/🦀️.rs")]
    sources[effect_path.removeprefix("tree/")]=z.read(effect_path).decode()
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
host,=[src for path,src in sources.items() if "/🖱️scene-interaction/" in path]
aggregate=host.split("mod canvas_mounted_frame_effects {\n",1)[1].rsplit("\n}\npub use canvas_mounted_frame_effects::",1)[0]
with ZipFile(generated/"wgpu-canvas-staged-hit-custody-dec13.zip") as z:
    input_path,=[p for p in z.namelist() if "/📥️input/🦀️.rs" in p]
    src=z.read(input_path).decode()
effects,=[src for path,src in sources.items() if "/🎁️frame-output/" in path]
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
fixture=(ticket/"check-canvas-mounted-painter-payload-dec13.rs").read_text()
fixture=fixture.replace("extern crate self as semio_framework_job;","use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};")
start=fixture.index("#[derive(Clone, Copy, Default)]\npub struct RetainedCloneGrant")
end=fixture.index("const GRANT:",start)
fixture=fixture[:start]+fixture[end:]
source=("pub mod geometry {\n"+geometry+"\n}\n"+registry+target+capacity+"\nmod canvas {\n"+aggregate+"\n}\n"
    +"pub mod scene_slots {\n"+slots+effects.replace("\nuse semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};","").replace("//! 🎁 Owns host paint effects until a retained frame can transfer them.","")+"\n}\n"
    +fixture+(ticket/"check-canvas-mounted-payload-install-dec13.rs").read_text())

source+="\n"+(ticket/"check-canvas-mounted-payload-reserve-dec13.rs").read_text()
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build").resolve()
paths=[arg for d in sorted(cache.glob("*/*/out")) if d.is_dir() for arg in ("-L","dependency="+str(d))]
for short,suffix in (("job","f407eafd877c74fe"),("value","c2fd20ac28986b25")):
    crate="semio_framework_"+short
    package=cache/("semio-framework-"+short)
    library,=package.glob("*/out/lib"+crate+"-"+suffix+".rlib")
    paths.extend(("--extern",crate+"="+str(library.with_suffix(".rmeta")),"--extern",crate+"="+str(library)))
binary=generated/("mount-payload-reserve.exe" if sys.platform=="win32" else "mount-payload-reserve")
response=generated/"mount-payload-reserve.rsp"
try:
    response.write_text("\n".join(paths)+"\n")
    sp.run(rust+["--test","-A","dead_code","@"+str(response),"-","-o",str(binary)],input=source,text=True,check=True)
    executed=sp.run([str(binary.resolve()),"--nocapture"],text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
    print(executed.stdout,end="")
    executed.check_returncode()
    observed=[(step,int(work)) for step,work in re.findall(r"INSTALL (\w+) (\d+)",executed.stdout)]
    cases=json.loads((ticket/"canvas-mounted-payload-install-cases-dec13.json").read_text())
    with sqlite3.connect(":memory:") as sql:
        sql.execute("CREATE TABLE cases (label TEXT, binding INT, sealed INT, occupied INT, duplicate INT, spare INT, items INT)")
        sql.executemany("INSERT INTO cases VALUES(?,?,?,?,?,?,?)",cases["cases"])
        expected=sql.execute("""
            WITH admission AS (
                SELECT rowid,occupied, 1+(occupied=0) AS price,
                       CASE WHEN NOT binding THEN 'Stale'
                            WHEN sealed OR duplicate THEN 'Refused'
                            WHEN occupied=0 AND NOT spare OR items<1+(occupied=0) THEN 'Pending'
                            ELSE 'Installed' END AS result
                  FROM cases
            )
            SELECT result, CASE WHEN result='Installed' THEN occupied+price ELSE 0 END
            FROM admission ORDER BY rowid
        """).fetchall()
    assert observed==expected,(observed,expected)
    print(f"{len(expected)} handoffs matched SQLite {sqlite3.sqlite_version}")
finally:
    binary.unlink(missing_ok=True)
    response.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
