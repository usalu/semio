
"""🧪 Exercise guarded typed commit from retained documents to the platform seam."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-final-frame-commit-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
for p,guard in manifest["bases"].items():
    path=Path(p)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None)==guard,p
def exact(fragment):
    src,=[src for path,src in sources.items() if fragment in path]
    return src
present=exact("/🎬️present-step-inner/")
a=present.index(".acknowledge_presented_input_after(input, input_candidate")
b=present.index("commit_prepared_canvas_frame(&mut cursor.frame.frame_effects",a)
c=present.index("self.gpu.prepared_present_step(gate_acknowledgement.packet()",b)
d=present.index("let mut replacement = gate_acknowledgement.commit()",c)
assert a<b<c<d<present.index("raster_release.commit();",d)
assert "Ok(false) | Err(CanvasFrameCommitError::Pending)" in present[c:d]
retained=exact("/🖱️scene-interaction/")
assert "return self.paint_slot_step(slot, cursor, draw, atlas, icons);" in retained
assert retained.index("mod canvas_mounted_frame_effects {") < retained.index("pub fn commit_prepared_canvas_frame<")

rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
print(f"{len(sources)} guarded sources parsed and final presenter ordering checked",flush=True)
cases=json.loads((ticket/"canvas-final-frame-commit-cases-dec13.json").read_text())
with sqlite3.connect(":memory:") as oracle:
    for label,count,duplicate,missing,stale,busy,gpu,outcome,called in cases:
        got,observed=oracle.execute("""SELECT status, status IN ('accepted','surface') FROM (SELECT CASE
        WHEN :count > 16 THEN 'capacity' WHEN :missing THEN 'invalid' WHEN :busy THEN 'pending'
        WHEN :duplicate OR :stale THEN 'stale' WHEN :gpu THEN 'accepted' ELSE 'surface' END status)""",
        dict(count=count,duplicate=duplicate,missing=missing,stale=stale,busy=busy,gpu=gpu)).fetchone()
        assert (got,bool(observed))==(outcome,called),label
print(f"{len(cases)} staged commit cases matched SQLite {sqlite3.sqlite_version}",flush=True)

owner=exact("/🎬️canvas-frame-acceptance/")
effects=exact("/🎁️frame-output/")
aggregate=retained.split("mod canvas_mounted_frame_effects {\n",1)[1].rsplit("\n}\npub use canvas_mounted_frame_effects::",1)[0]
engine=next(p.split("/🎯️targets/🧊️wgpu/🎭️scene-state/")[0] for p in sources if p.endswith("🎭️scene-state/🦀️.rs"))
registry=(Path(engine)/"🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🦀️.rs").read_text().split("\n#[cfg(test)]",1)[0]
rows=["("+",".join(json.dumps(x,ensure_ascii=False) for x in case)+")" for case in cases]
source=("mod registry {\n"+registry+"\n}\nmod acceptance {\n"+owner+"\n}\nmod canvas {\n"+aggregate+"\n}\n"
    +"pub mod scene_slots {\n"+effects+"\npub struct SceneSlot<'a>(&'a str); pub struct ScenePaintCursor; pub enum ScenePaintStep {Fault, Complete}\n}\n"
    +"const CASES:&[(&str,usize,bool,bool,bool,bool,bool,&str,bool)]=&["+(",".join(rows))+"];\n"
    +(ticket/"check-canvas-final-frame-commit-dec13.rs").read_text())
binary=generated/("final-canvas.exe" if sys.platform=="win32" else "final-canvas")
try:
    sp.run(rust+["--test","-A","dead_code","-","-o",str(binary)],input=source,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
print("Actual surface map SHA-256",sha256(registry.encode()).hexdigest())
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
