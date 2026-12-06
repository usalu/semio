"""📋 Compare complete inventory pin observations on the live repository."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
candidate, prior = map(Path, sys.argv[1:])
env = {k: v for k, v in os.environ.items() if not k.startswith("SEMIO_") and k != "REPO_ROOT"}
rows = []
for locale in ("en", "de"):
    def pins(exe):
        output = subprocess.check_output([exe, "--repo", root, "--lang=" + locale, "tools", "list", "--json"], cwd=root, env=env, timeout=30)
        return {row["id"]: row["pin"] for row in json.loads(output)}
    expected = pins(prior)
    actual = pins(candidate)
    assert expected == actual, [(name, expected.get(name), actual.get(name)) for name in expected.keys() | actual.keys() if expected.get(name) != actual.get(name)]
    pinned = [name for name, pin in actual.items() if pin.get("version") is not None]
    assert pinned and "cargo" in pinned
    rows.append(dict(locale=locale, entries=len(actual), withVersion=len(pinned)))
with candidate.open("rb") as file:
    digest = hashlib.file_digest(file, "sha256").hexdigest()
(ticket / "🗑️generated/routes" / ("live-pin-inventory-" + digest[:12] + ".json")).write_text(json.dumps(dict(subject=digest, rows=rows), indent=2))
print(rows)
