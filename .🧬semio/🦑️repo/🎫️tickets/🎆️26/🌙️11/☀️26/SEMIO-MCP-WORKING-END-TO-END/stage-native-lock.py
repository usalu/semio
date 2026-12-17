#!/usr/bin/env python3
"""🔒️ Retain the proven isolated Cargo lock as part of the ticket stage."""
import hashlib
import json
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
prior = generated / "native-stage"
stage = generated / (sys.argv[2] if len(sys.argv) > 2 else prior.name)
if stage.parent != generated or not stage.name.startswith("native-stage"):
    raise SystemExit("declared native ticket stage required")
overlay = Path(sys.argv[1]).resolve(strict=True)
record = json.loads((generated / "native-stage-metadata-digests.json").read_text())
declaration = json.loads((stage / "stage.json").read_text())
root = Path.cwd()
digest = lambda data: hashlib.sha256(data).hexdigest()
live_lock = (root / "Cargo.lock").read_bytes()
isolated_lock = (overlay / "Cargo.lock").read_bytes()
if digest(live_lock) != record["after"]["liveLock"] or digest(isolated_lock) != record["after"]["stageLock"]:
    raise SystemExit("live or isolated lock changed after metadata")
for path, base in declaration["bases"].items():
    if digest((root / path).read_bytes()) != base:
        raise SystemExit(f"live stage base changed: {path}")
    if path != "Cargo.lock" and (stage / "tree" / path).read_bytes() != (prior / "tree" / path).read_bytes():
        raise SystemExit(f"staged manifest changed since resolution: {path}")
(stage / "tree" / "Cargo.lock").write_bytes(isolated_lock)
declaration["bases"]["Cargo.lock"] = digest(live_lock)
pending = stage / "stage.json.tmp"
pending.write_text(json.dumps(declaration, ensure_ascii=False, indent=2) + "\n")
pending.replace(stage / "stage.json")
print(f"staged isolated lock {digest(isolated_lock)}")
