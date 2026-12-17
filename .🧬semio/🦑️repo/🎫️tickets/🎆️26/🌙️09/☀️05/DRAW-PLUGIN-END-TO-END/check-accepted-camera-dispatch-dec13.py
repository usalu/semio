
"""🧪 Exercise accepted dispatch with original native camera storage."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess as sp
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-canvas-accepted-camera-dispatch-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
for p,guard in manifest["bases"].items():
    path=Path(p)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None)==guard
driver, = [src for p,src in sources.items() if "/📷️scene-camera-dispatch/" in p]
camera_path, = [Path(p.split("/🎯️targets/🧊️wgpu/🎭️scene-state/")[0])/"🧱️elements/🎞️Scenes/⏱️camera/🦀️.rs"
    for p in sources if p.endswith("🎭️scene-state/🦀️.rs")]
camera = camera_path.read_text()
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
cases=json.loads((ticket/"accepted-camera-dispatch-cases-dec13.json").read_text())
with sqlite3.connect(":memory:") as oracle:
    for label,stored,accepted,generation,revision,funded,wanted,deadline in cases:
        got,observed=oracle.execute("""SELECT status, CASE WHEN status='complete' THEN max(:stored,:accepted+120)
            ELSE :stored END FROM (SELECT CASE WHEN :generation<>5 OR :revision<>11 THEN 'superseded'
            WHEN :stored>=:accepted+120 OR :funded THEN 'complete' ELSE 'refused' END AS status)""",
            dict(stored=stored,accepted=accepted,generation=generation,revision=revision,funded=funded)).fetchone()
        assert (got,observed)==(wanted,deadline),label
print(f"{len(cases)} dispatch cases matched SQLite {sqlite3.sqlite_version}",flush=True)

def range_of(start,end):
    return driver[driver.index(start):driver.index(end)]
metadata=range_of("#[derive(Clone, Copy, PartialEq)]","fn camera_owns_surface")
grant=range_of("fn intersect_camera_grants","/// 🪙️ Receives the exact host bootstrap")
accepted=range_of("type CameraDeadlines =","pub enum SceneCameraDispatchStep")
module=(metadata+grant+accepted).replace("type CameraDeadlines =", "pub(super) type CameraDeadlines =").replace(
    "fn queue_scene_camera_deadline(", "pub(super) fn queue_scene_camera_deadline(")
def literal(value):
    return json.dumps(value,ensure_ascii=False)
rows=["("+",".join([literal(label),str(float(stored)),str(float(accepted)),str(generation),str(revision),
    literal(funded),literal(wanted),str(float(deadline))])+")"
    for label,stored,accepted,generation,revision,funded,wanted,deadline in cases]
storage = camera.split('\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]',1)[0]
source=("mod camera_storage {\n"+storage+"\n}\nmod dispatch {\nuse super::*;\n"+module+"\n}\n"
    +"const CASES:&[(&str, f64, f64, u64, u32, bool, &str, f64)]=&["+(",".join(rows))+"];\n"
    +(ticket/"check-accepted-camera-dispatch-dec13.rs").read_text())
binary=generated/("accepted-cam.exe" if sys.platform=="win32" else "accepted-cam")
try:
    sp.run(rust+["--test","-A","dead_code","-","-o",str(binary)],input=source,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
print("Actual camera store SHA-256",sha256(camera.encode()).hexdigest())
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
