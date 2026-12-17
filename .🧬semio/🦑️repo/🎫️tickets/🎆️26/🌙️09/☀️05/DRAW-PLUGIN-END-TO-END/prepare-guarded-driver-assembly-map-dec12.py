"""🧩 Materialize exact guarded driver sources for the assembly test loader."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
stage = generated / "guarded-draw-driver-checkout-laws-r2-dec12.zip"
assert hashlib.sha256(stage.read_bytes()).hexdigest() == "f76ed1c09c22e297271d2a77b743e8f9ea071d46f7d5457af2e42aa94edd6444"
with zipfile.ZipFile(stage) as archive:
    sources = {path[5:]: archive.read(path).decode() for path in archive.namelist() if path.startswith("tree/")}
with zipfile.ZipFile(generated / "guarded-draw-driver-peer-inputs-dec12.zip") as archive:
    evidence = json.loads(archive.read("manifest.json"))
    heads = evidence["entries"].copy()
    for row in sorted(evidence["matches"], key=lambda item: item["hlc"]):
        heads[row["path"]] = row
    for path in evidence["live"]:
        assert path not in sources
        sha = heads[path]["sha256"]
        body = archive.read("peer/" + sha)
        assert hashlib.sha256(body).hexdigest() == sha
        sources[path] = body.decode()
(generated / "guarded-driver-checkout-laws-assembly-r2-dec12.json").write_text(json.dumps(sources, ensure_ascii=False))
