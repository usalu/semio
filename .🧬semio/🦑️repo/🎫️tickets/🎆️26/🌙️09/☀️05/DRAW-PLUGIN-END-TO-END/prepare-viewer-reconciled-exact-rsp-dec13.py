#!/usr/bin/env python3
"""🧷 Prepare exact prior Draw compiler externs with reconciled scene inputs."""
import hashlib
import json
import os
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
prior, out = generated / "vpr2", generated / "vfr4"
assert not out.exists()
out.mkdir()
pins = json.loads((generated / "vpr2-pins.json").read_text())
rebuild = {"libsemio_s_artifact_draw_drawing_scene.rmeta", "libsemio_s_artifact_draw_drawing_scene_paint.rmeta", "libsemio_s_artifact_draw_drawing_scene_mounted.rmeta"}
for name,digest in pins.items():
    if name in rebuild: continue
    src=prior/name
    assert hashlib.sha256(src.read_bytes()).hexdigest()==digest, name
    os.link(src,out/name)
source=(ticket/"check-viewer-reconciled-metadata-r3-dec13.py").read_text()
old='if not plan_only:\n    print(build(root["id"]), flush=True)'
new='''if not plan_only:
    scene = Path.cwd() / "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene"
    for label, path in (("scene", scene / "🦀️.rs"), ("mounted", scene / "🧵️mounted/🦀️.rs")):
        (output / (label + ".rs")).write_text(rewritten(path.resolve()))
        print("materialized",label,flush=True)'''
assert source.count(old)==1
source=source.replace(old,new).replace('authority = generated / ("n" + hashlib.sha256(scope.encode()).hexdigest()[:5])','authority = generated / ("q" + hashlib.sha256(scope.encode()).hexdigest()[:5])')
(ticket/"materialize-viewer-reconciled-exact-dec13.py").write_text(source)
print("hardlinked",len(pins)-len(set(pins)&rebuild))
