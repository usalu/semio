"""🔎 Select exact source members from the current Draw editor and driver stages."""

import json
import re
import zipfile
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as overlay:
    paths = set(json.loads(overlay.read("manifest.json"))["files"])
checker = (ticket / "check-draw-editor-coherent-abi-dec12.py").read_text()
identities = re.findall(r'^    \("([^"]+)", "[a-f0-9]{64}"\),$', checker, re.MULTILINE)
assert "draw-plugin-archive-frontier-r2-dec12" in identities
identities.append("guarded-draw-driver-checkout-laws-r2-dec12")
for identity in identities:
    with zipfile.ZipFile(generated / f"{identity}.zip") as archive:
        paths.update(json.loads(archive.read("stage.json"))["bases"])
assert 200 < len(paths) < 230
scope = {"snapshot": "1797043018788-000000-g1-server", "paths": sorted(paths)}
(generated / "draw-editor-full-peer-scope-dec12.json").write_text(json.dumps(scope, ensure_ascii=False))
