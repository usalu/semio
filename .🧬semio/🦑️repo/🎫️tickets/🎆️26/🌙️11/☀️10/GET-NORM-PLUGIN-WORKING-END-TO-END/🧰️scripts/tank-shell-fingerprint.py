#!/usr/bin/env python3
"""🔐 Capture and verify the source preimages and staged owners for the tank shell cut."""
from pathlib import Path
import hashlib
import json
import os
import sys

TICKET = Path(__file__).resolve().parent.parent
MANIFEST = TICKET / os.environ.get("TANK_SHELL_FINGERPRINT_NAME", "tank-shell-source-fingerprints.json")
PATCHES = ("tank-shell-integration.patch", "tank-shell-fixtures.patch")
ROOT = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any")
MUT = ROOT / "🧬️schema/🧬️mutations"
KINDS = ("open-tank-shell-assessment", "withdraw-tank-shell-assessment", "document-tank-shell-section", "withdraw-tank-shell-section", "record-tank-shell-basis", "record-tank-shell-roster-evidence")
EXTRA = (ROOT / "🧬️schema/🛢️tank/🧱️shell-coverage/🦀️.rs", ROOT / "🧬️schema/🛢️tank/🧱️shell-coverage/🔣️.schema.json", ROOT / "🧬️schema/🛢️tank/🧱️shell-coverage/📜️events.schema.json", ROOT / "🧬️schema/📐️formulas/🛢️tank-shell/🦀️.rs", ROOT / "🧬️schema/📐️formulas/🛢️tank-shell-model/🦀️.rs", ROOT / "🧬️schema/🔺️diff/🧱️rows/🏭️assets/🦀️.rs", ROOT / "🧬️schema/📐️formulas/🦀️.rs", ROOT / "🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/🦀️.rs")

def sha(data):
    return hashlib.sha256(data).hexdigest()

def paths_and_owners():
    states = {}
    staged = set()
    patch_hashes = {}
    for name in PATCHES:
        data = (TICKET / name).read_bytes()
        patch_hashes[name] = sha(data)
        lines = data.decode("utf-8").splitlines()
        for i, line in enumerate(lines):
            if not line.startswith("--- "):
                continue
            before = line[4:]
            after = lines[i + 1]
            if not after.startswith("+++ b/"):
                raise ValueError(f"bad patch header: {name}:{i + 1}")
            path = after[6:]
            desired = "absent" if before == "/dev/null" else "present"
            if path in states and states[path] != desired:
                raise ValueError(f"inconsistent preimage: {path}")
            states[path] = desired
            staged.add(path)
    for path in EXTRA:
        states.setdefault(str(path), "present")
    for kind in KINDS:
        owner = MUT / ("🛢️" + kind)
        for rel in ("🦀️.rs", "🔣️.json", "🧬️schema/🔣️.json", "🧬️schema/🟦️.ts"):
            if str(owner / rel) not in staged:
                raise ValueError(f"missing staged owner: {owner / rel}")
        patch = (TICKET / PATCHES[0]).read_text()
        if f"record {kind} tag=" not in patch or f'/{kind}/schema.json' not in patch:
            raise ValueError(f"missing staged registry or binary protocol: {kind}")
    return states, patch_hashes

def current():
    states, patches = paths_and_owners()
    files = {}
    for name, state in sorted(states.items()):
        path = Path(name)
        if path.is_symlink():
            raise ValueError(f"source is a symlink: {name}")
        if state == "absent":
            if path.exists():
                raise ValueError(f"new owner already exists: {name}")
            files[name] = None
        else:
            if not path.is_file():
                raise ValueError(f"required source is missing: {name}")
            files[name] = sha(path.read_bytes())
    return {"version": 1, "patches": patches, "owners": list(KINDS), "files": files}

def main():
    actual = current()
    if sys.argv[1:] == ["--capture"]:
        if MANIFEST.exists():
            raise SystemExit("retained fingerprint already exists; inspect changes before replacing it")
        MANIFEST.write_text(json.dumps(actual, ensure_ascii=False, indent=2) + "\n")
    elif not sys.argv[1:]:
        expected = json.loads(MANIFEST.read_text())
        if actual != expected:
            changed = [key for key in sorted(set(expected["files"]) | set(actual["files"])) if expected["files"].get(key) != actual["files"].get(key)]
            raise SystemExit(f"fingerprint changed: patches={expected['patches'] != actual['patches']}; sources={changed[:10]}")
    else:
        raise SystemExit("usage: tank-shell-fingerprint.py [--capture]")
    print(f"Verified {len(actual['files'])} source preimages, {len(KINDS)} complete staged owners, and {len(PATCHES)} patch digests.")

if __name__ == "__main__":
    main()
