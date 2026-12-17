
"""🧪 Exercise actual staged hit storage with the first-party Rect implementation."""
from hashlib import sha256
import json,re,sqlite3
from pathlib import Path
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-staged-hit-custody-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
for p,guard in manifest["bases"].items():
    path=Path(p)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None)==guard,p
src,=[source for path,source in sources.items() if "/📥️input/🦀️.rs" in path]
host,=[source for path,source in sources.items() if "/🖱️scene-interaction/" in path]
runtime,=[source for path,source in sources.items() if "/🧠️app-runtime/" in path]
first=host.index("    fn handoff_retained_frame(")
assert first < host.index("activate_staged_hits",first) < host.index("effects.push_prepared(output)",first)
check=runtime.index("has_staged_hit_reservations()")
assert runtime.index("if complete {",runtime.index("cursor.chrome.frame_effects.failed()")) < check < runtime.index("seal_presented_input_candidate",check)
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
cases=json.loads((ticket/"canvas-staged-hit-cases-dec13.json").read_text())
for name,steps in cases:
    with sqlite3.connect(":memory:") as d:
        d.executescript("""CREATE TABLE hits (seq INTEGER PRIMARY KEY, target INTEGER, state TEXT);
        CREATE TABLE place (name TEXT); INSERT INTO place VALUES ('pending');""")
        for op,id,expected,winner in steps:
            if op in ("reserve","register"):
                d.execute("INSERT INTO hits(target,state) VALUES (?,?)",(id,"reserved" if op=="reserve" else "pending"))
                passed=True
            elif op=="retire":
                passed=bool(d.execute("DELETE FROM hits WHERE seq=(SELECT max(seq) FROM hits WHERE state IN ('pending','reserved','previous'))").rowcount)
            elif op=="activate":
                passed=bool(d.execute("UPDATE hits SET state='pending' WHERE state='reserved' AND target=?",(id,)).rowcount)
            elif op=="publish":
                passed=not d.execute("SELECT EXISTS(SELECT 1 FROM hits WHERE state='reserved')").fetchone()[0]
                if passed:
                    d.execute("UPDATE hits SET state=CASE state WHEN 'resolved' THEN 'previous' WHEN 'pending' THEN 'resolved' ELSE 'discard' END")
            else:
                assert op=="repeat in batch"
                passed=False
            visible=d.execute("SELECT target FROM hits WHERE state='resolved' ORDER BY seq DESC LIMIT 1").fetchone()
            assert (passed,visible[0] if visible else 0)==(expected,winner),(name,op,id)
print(f"{sum(len(steps) for _,steps in cases)} transitions matched SQLite {sqlite3.sqlite_version}",flush=True)

geometry=Path("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎭️theme/📐️geometry/🦀️.rs").read_text()
registry=src[src.index("pub struct HitRegistry<E> {"):src.index("pub struct InputState<E> {")]
target=src[src.index("#[derive(Clone, Debug)]\npub struct HitTarget<E> {"):src.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum DragAxis")]
capacity=re.search(r"^const HIT_TARGET_CAPACITY:.*;$",src,re.M)[0]
rows=["("+json.dumps(name)+",&["+(",".join("("+",".join(json.dumps(x) for x in step)+")" for step in steps))+"])" for name,steps in cases]
harness=("mod geometry {\n"+geometry+"\n}\nuse geometry::Rect;\n"+registry+target+capacity+"\n"
    +"const CASES:&[(&str,&[(&str,u32,bool,u32)])]=&["+(",".join(rows))+"];\n"
    +(ticket/"check-canvas-staged-hit-dec13.rs").read_text())
binary=generated/("staged-hit.exe" if sys.platform=="win32" else "staged-hit")
try:
    sp.run(rust+["--test","-A","dead_code","-","-o",str(binary)],input=harness,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(harness.encode()).hexdigest())
