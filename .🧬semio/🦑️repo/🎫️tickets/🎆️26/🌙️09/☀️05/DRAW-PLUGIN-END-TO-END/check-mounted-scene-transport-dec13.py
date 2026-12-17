
"""🧪 Exercise guarded frame transport ownership with a language-neutral oracle."""
from hashlib import sha256
import json
from pathlib import Path
import re
import sqlite3
import subprocess as sp
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-scene-transport-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest = json.loads(z.read("stage.json"))
    sources = {key:z.read("tree/"+key).decode() for key in manifest["bases"]}
for key, expected in manifest["bases"].items():
    path = Path(key)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None) == expected, key

def exact(fragment):
    source, = [source for key,source in sources.items() if fragment in key]
    return source

panel = exact("🪀️view-panels/🖼️chrome-frame-and-main-window/")
advance = panel[panel.index("pub fn advance("):].split("\n    }",1)[0]
assert "self.child = ShellChromeChildCursor::default()" in advance and "frame_effects" not in advance
routes = [line for p,src in sources.items() if "/📥️staging/" in p
          for line in src.splitlines() if "render_ui_document_step(" in line]
assert len(routes) == 7 and all("Some(frame_effects)" in line for line in routes)
runtime = exact("🧊️renderer/🧠️app-runtime/")
assert runtime.index("cursor.chrome.frame_effects.failed()") < runtime.index("seal_presented_input_candidate")
assert "std::mem::take(&mut cursor.chrome.frame_effects)" in runtime
assert "std::mem::take(&mut partial.frame_effects)" in runtime
assert "std::mem::take(&mut self.frame_effects)" in exact("/📋️frame-preparation/")
mounted = exact("/🖥️frame-into-step-and-frame/")
admitted = mounted.index("host.admit_retained_frame_handoff()")
appended = mounted.index("target.step_retained_append(token)",admitted)
assert admitted < appended < mounted.index("host.handoff_retained_frame",appended)
present = exact("/🎬️present-step-inner/")
assert present.index("!cursor.frame.frame_effects.is_empty()") < present.index("self.gpu.begin_prepared(")
(generated/(name+"-scope.json")).write_text(json.dumps(
    dict(snapshot="1797043018788-000000-g1-server", paths=manifest["bases"]), ensure_ascii=False))
rust = ["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed = "\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
print(f"{len(sources)} guarded Rust paths parsed and all seven shell routes checked",flush=True)

cases = json.loads((ticket/"mounted-scene-transport-cases-dec13.json").read_text())
for scenario in cases:
    with sqlite3.connect(":memory:") as database:
        database.executescript("""
        CREATE TABLE owner (position INTEGER PRIMARY KEY, phase INTEGER);
        CREATE TABLE state (failed INTEGER DEFAULT 0, closed INTEGER DEFAULT 0);
        INSERT INTO state DEFAULT VALUES;""")
        for op,key,expected,count in scenario["ops"]:
            if op in ("push","unsealed"):
                allowed, = database.execute("""
                  SELECT NOT failed AND NOT closed AND (SELECT COUNT(*) FROM owner) < 16
                  FROM state""").fetchone()
                passed = op == "push" and bool(allowed)
                if passed:
                    database.execute("INSERT INTO owner VALUES(?,2)",(key-1,))
                else:
                    database.execute("UPDATE state SET failed=1")
            elif op == "take":
                passed = bool(database.execute("""UPDATE owner SET phase=0 WHERE position=? AND phase=2
                    AND (SELECT NOT failed AND NOT closed FROM state)""",(key,)).rowcount)
            elif op == "cancel":
                database.execute("UPDATE state SET closed=1")
                passed = False
            elif op == "retire":
                passed = bool(database.execute("""UPDATE owner SET phase=phase-1 WHERE position=
                    (SELECT MAX(position) FROM owner WHERE phase>0)""").rowcount)
            else:
                passed = op == "reset"
            occupied, = database.execute("SELECT COUNT(*) FROM owner WHERE phase>0").fetchone()
            assert (passed, occupied) == (expected,count), (scenario["name"],op,key)
print(f'{sum(len(case["ops"]) for case in cases)} transitions matched SQLite {sqlite3.sqlite_version}',flush=True)

lit = lambda x: json.dumps(x,ensure_ascii=False)
rows = []
for case in cases:
    ops = ",".join("("+",".join(lit(x) for x in op)+")" for op in case["ops"])
    rows.append("("+lit(case["name"])+",&["+ops+"])")
source = ("mod effects {\n"+exact("/🎁️frame-output/")+"\n}\n"
          "const SCENARIOS: &[(&str, &[(&str, usize, bool, usize)])] = &["+(",".join(rows))+"];\n"
          +(ticket/"check-mounted-scene-transport-dec13.rs").read_text())
binary = generated/("ms-trans.exe" if sys.platform=="win32" else "ms-trans")
try:
    sp.run(rust+["--test","-A","dead_code","-","-o",str(binary)],input=source,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
