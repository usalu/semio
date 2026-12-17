#!/usr/bin/env python3
"""🧪 Replay three Draw owners with the exact prior metadata extern identities."""
import hashlib
import os
import subprocess
from pathlib import Path

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
prior, out = generated / "vpr2", generated / "vfr4"
stage = generated / "draw-mounted-fully-reconciled-dec13.zip"
assert hashlib.sha256(stage.read_bytes()).hexdigest() == "bdaafb07b9260b46e18e7eb161432929a4fcfb9973b5e51424ff5e5f3cd13ce3"
names = ("semio_s_artifact_draw_drawing_scene", "semio_s_artifact_draw_drawing_scene_paint", "semio_s_artifact_draw_drawing_scene_mounted")
for index,name in enumerate(names):
    response = (prior / f"{name}-.rsp").read_text()
    response = response.replace(str(prior),str(out))
    if index != 1:
        old = str(out / f"{name}-.rs")
        new = str(out / ("scene.rs" if index == 0 else "mounted.rs"))
        assert response.count(old)==1
        response=response.replace(old,new)
    target=out/f"{name}-exact.rsp"
    target.write_text(response)
    print("checking",name,flush=True)
    result=subprocess.run(["repo","tools","exec","--light","rustc","--","@"+str(target)],text=True,capture_output=True,timeout=180,env={**os.environ,"TMPDIR":str(out)})
    if result.returncode:
        print(result.stdout[-10000:],result.stderr[:20000],flush=True)
        raise SystemExit(result.returncode)
    artifact=out/f"lib{name}.rmeta"
    assert artifact.is_file()
    print("metadata",name,hashlib.sha256(artifact.read_bytes()).hexdigest(),flush=True)
