#!/usr/bin/env python3
"""🧭 Prepare a focused graph check with captured scene sources and the paired adapter."""
from pathlib import Path

ticket = Path(__file__).parent
source = (ticket / "check-draw-editor-coherent-abi-dec12.py").read_text()
old = 'output = generated / ("eabi-plan" if plan_only else "eabi-" + scope.removeprefix("semio_plugin_"))'
new = 'output = generated / ("cbabi-plan" if plan_only else "cbabi-" + scope.removeprefix("semio_plugin_"))'
assert source.count(old) == 1
source = source.replace(old, new)
marker = 'protected = "🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/"'
assert source.count(marker) == 1
injected = '''with zipfile.ZipFile(generated / "canvas-ui-scene-peer-dec12.zip") as source:
    assert hashlib.sha256((generated / "canvas-ui-scene-peer-dec12.zip").read_bytes()).hexdigest() == "43b3816302c1915985b3a2ef53a3538c20f3d15fc62e237b2787b643aea4eb69"
    evidence = json.loads(source.read("manifest.json"))
    heads = dict(evidence["entries"])
    for event in sorted(evidence["matches"], key=lambda row: row["hlc"]):
        heads[event["path"]] = event
    for name, local in evidence["live"].items():
        head = heads.get(name)
        digest = head.get("sha256") if head and head["operation"] == "put" else None
        if digest != local and digest:
            body = source.read("peer/" + digest)
            assert hashlib.sha256(body).hexdigest() == digest
            staged[(checkout / name).resolve()] = body.decode()
with zipfile.ZipFile(generated / "canvas-borrowed-lanes-dec12.zip") as source:
    assert hashlib.sha256((generated / "canvas-borrowed-lanes-dec12.zip").read_bytes()).hexdigest() == "3574114da1dac83424f977614880595b0aa752783e0505b47895d8db4d43924e"
    manifest = json.loads(source.read("stage.json"))
    for name in manifest["bases"]:
        staged[(checkout / name).resolve()] = source.read("tree/" + name).decode()

'''
source = source.replace(marker, injected + marker)
(ticket / "check-canvas-borrowed-graph-dec12.py").write_text(source)
