#!/usr/bin/env python3
"""🔁 Rebuild the three prior metadata owners that depend on the new scene."""
import hashlib
import json
import os
import subprocess
from pathlib import Path

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
prior, out = generated / "vpr2", generated / "vfr4"
pins = json.loads((generated / "vpr2-pins.json").read_text())
names = ("semio_s_artifact_draw_drawing_mutations", "semio_s_artifact_draw_drawing_host_arena")
for name in names:
    target=out/f"lib{name}.rmeta"
    if target.exists():
        assert hashlib.sha256(target.read_bytes()).hexdigest()==pins[target.name]
        target.unlink()
graph=json.loads((generated/"draw-materialize-focused-graph.json").read_text())["graph"]["units"]
for name in names:
    response=(prior/f"{name}-.rsp").read_text().replace(str(prior),str(out))
    path=out/f"{name}-exact.rsp";path.write_text(response)
    print("checking",name,flush=True)
    unit, = (unit for unit in graph if unit["name"]==name and unit["kind"]=="library")
    env={**os.environ,"TMPDIR":str(out),**{key:value for key,value in unit["compilerEnvironment"].items() if value is not None and key.startswith("CARGO_")}}
    result=subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(path)],text=True,capture_output=True,timeout=180,env=env)
    if result.returncode:
        print(result.stdout[-10000:],result.stderr[:20000],flush=True)
        raise SystemExit(result.returncode)
    target=out/f"lib{name}.rmeta"
    assert target.is_file()
    print("metadata",name,hashlib.sha256(target.read_bytes()).hexdigest(),flush=True)
