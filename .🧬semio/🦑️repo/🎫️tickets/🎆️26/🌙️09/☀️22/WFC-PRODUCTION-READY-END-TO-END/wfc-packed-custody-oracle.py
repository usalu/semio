"""🧪 Verify the packed custody cases independently with Python hashlib and file copies."""

import hashlib
import json
from pathlib import Path
import shutil
import tempfile

folder = Path(__file__).parent
fixture = json.loads((folder / "wfc-packed-custody-cases.json").read_text(encoding="utf-8"))
digest = lambda data: hashlib.sha256(data).hexdigest()
original = fixture["original"].encode()
asset = fixture["assetPath"]
extra = fixture["unlistedPath"]
files = {"index.html": fixture["index"].encode(), asset: original}
manifest = json.dumps({path: digest(body) for path, body in files.items()}, sort_keys=True).encode()
pin = digest(manifest)


def hold(source, target, supplied):
    if not supplied or digest(manifest) != supplied:
        return "reject"
    for path, expected in json.loads(manifest).items():
        shutil.copyfile(source / path, target / path)
        if digest((target / path).read_bytes()) != expected:
            return "reject"
    return "accept"


generated = folder / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="o-", dir=generated) as workspace:
    workspace = Path(workspace)
    source, target, rejected = [workspace / name for name in ("s", "t", "r")]
    for directory in (source, target, rejected):
        directory.mkdir()
    for path, body in {**files, extra: fixture["unlisted"].encode()}.items():
        (source / path).write_bytes(body)
    assert hold(source, target, pin) == "accept"
    before = (target / asset).read_text(encoding="utf-8")
    (source / asset).write_text(fixture["replacement"], encoding="utf-8")
    result = {
        "before": {"status": 200, "body": before},
        "after": {"status": 200, "body": (target / asset).read_text(encoding="utf-8")},
        "unlisted": {"status": 200 if (target / extra).exists() else 404},
        "tamperedSource": hold(source, rejected, pin),
        "missingPin": hold(source, rejected, ""),
        "wrongPin": hold(source, rejected, "0" * 64),
    }
    assert result == fixture["expected"], result
    print(json.dumps(result, sort_keys=True))
