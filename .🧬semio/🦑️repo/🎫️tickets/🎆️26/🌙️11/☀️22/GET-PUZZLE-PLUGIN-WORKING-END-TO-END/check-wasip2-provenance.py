"""🔎 Audit a Puzzle component's exact Cargo fingerprint closure without changing it."""

import hashlib
import json
import os
import struct
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

root = Path.cwd().resolve()
generated = Path(__file__).resolve().parent / "🗑️generated"
lane = generated / "builder/lane-wasip2"
component = lane / "t/wasm32-wasip2/prototype/semio_hub_puzzle_component.wasm"
stamp = generated / "codex-wasip2-current-source-hashes.tsv"
log = generated / "codex-wasip2-current-inodes-dec02.log"
metadata = generated / "codex-framework-emission-metadata.json"
late = ["🧰️framework/🔨️modules/🧵️job/🛬️receiving/🪙️budget/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📜️report-replay/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/⚠️failure/🦀️.rs"]
watched = [line.split("\t", 1)[1] for line in stamp.read_text().splitlines()] + late
roots = [lane / "b/wasm32-wasip2/prototype/build", lane / "b/prototype/build"]
problems = []
def report(status, message):
    print(f"{status}: {message}")
    if status != "MATCH": problems.append(status)
index = defaultdict(list)
for directory in roots:
    for path in directory.glob("*/*/fingerprint/*.json"):
        marker = path.with_suffix("")
        if marker.is_file():
            value = marker.read_text().strip()
            if len(value) == 16:
                index[value].append(path)

roots_found = list(roots[0].glob("semio-hub-puzzle-component/*/fingerprint/lib-semio_hub_puzzle_component.json"))
complete = log.exists() and any(line.lstrip().startswith("Finished `prototype` profile") for line in log.open())
if not component.exists() or not complete or component.stat().st_mtime_ns < stamp.stat().st_mtime_ns:
    report("PREBUILT", "no fresh finished component receipt")
if len(roots_found) != 1:
    raise SystemExit(f"MISSING_EVIDENCE: expected one component fingerprint, found {len(roots_found)}")
component_unit = roots_found[0]
report("MISSING_EVIDENCE", "no receipt binds this Cargo fingerprint to the component bytes")
if component.exists() and component_unit.stat().st_mtime_ns > component.stat().st_mtime_ns:
    report("MISSING_EVIDENCE", "component fingerprint postdates artifact")

packages = {p["name"]: Path(p["manifest_path"]).parent for p in json.loads(metadata.read_text())["packages"]}
queue = [component_unit]
selected = set()
missing = []
while queue:
    path = queue.pop()
    if path in selected:
        continue
    selected.add(path)
    for _, name, _, number in json.loads(path.read_text()).get("deps", []):
        key = int(number).to_bytes(8, "little").hex()
        hits = index.get(key, [])
        named = [hit for hit in hits if hit.stem.removeprefix("lib-") == name]
        if len(named) == 1:
            hits = named
        if len(hits) != 1:
            missing.append(f"{name}:{key} ({len(hits)} matches)")
        else:
            queue.append(hits[0])

def decode(data):
    pos = 0
    def take(n):
        nonlocal pos
        if pos + n > len(data):
            raise ValueError("truncated dep-info")
        value = data[pos:pos+n]
        pos += n
        return value
    def u8(): return take(1)[0]
    def u32(): return struct.unpack("<I", take(4))[0]
    def chunk(): return take(u32())
    if take(6) != b"\x01\x00\x00\x00\xff\x01":
        raise ValueError("unknown dep-info format")
    files = []
    for _ in range(u32()):
        kind, path, present = u8(), chunk().decode(), u8()
        if kind > 1 or present > 1:
            raise ValueError("unknown dep-info flag")
        size = struct.unpack("<Q", take(8))[0] if present else None
        checksum = chunk().decode() if present else None
        files.append((kind, path, size, checksum))
    for _ in range(u32()):
        chunk()
        if u8(): chunk()
    if pos != len(data): raise ValueError("trailing dep-info bytes")
    return files

evidence = defaultdict(list)
for fingerprint in selected:
    package = fingerprint.parents[2].name
    dep = fingerprint.parent / ("dep-" + fingerprint.stem)
    if not dep.exists():
        continue
    try:
        records = decode(dep.read_bytes())
    except (ValueError, UnicodeError) as error:
        missing.append(f"{dep}: {error}")
        continue
    for kind, name, size, checksum in records:
        path = Path(name)
        if not path.is_absolute():
            if kind or package not in packages: continue
            path = packages[package] / path
        path = path.resolve()
        for watched_path in watched:
            if path == (root / watched_path).resolve():
                evidence[watched_path].append((fingerprint, size, checksum))

hash_file = generated / f"provenance-hashes-{os.getpid()}.json"
hash_command = ['repo', 'tools', 'exec', '--light', 'node', '--', '--input-type=module', '-e', 'import {blake3} from "@noble/hashes/blake3.js"; import {readFileSync,writeFileSync} from "node:fs"; writeFileSync(process.argv[1],JSON.stringify(process.argv.slice(2).map(file=>Buffer.from(blake3(readFileSync(file))).toString("hex"))));', str(hash_file), *[str(root / path) for path in watched]]
try:
    result = subprocess.run(hash_command, cwd=root, text=True, capture_output=True, check=True)
    blake3_hashes = dict(zip(watched, json.loads(hash_file.read_text()), strict=True))
except (OSError, ValueError, subprocess.SubprocessError):
    blake3_hashes = {}
finally:
    hash_file.unlink(missing_ok=True)

for path in watched:
    entries = evidence[path]
    if not entries:
        report("MISSING_EVIDENCE", f"{path} (no selected dep-info)")
        continue
    current = (root / path).read_bytes()
    for fingerprint, size, checksum in entries:
        if checksum is None:
            report("MISSING_EVIDENCE", f"{path} ({fingerprint}: no checksum)")
        elif checksum.startswith('blake3=') and path in blake3_hashes:
            actual = blake3_hashes[path]
            report('MATCH' if len(current) == size and actual == checksum.removeprefix('blake3=') else 'SOURCE_MISMATCH', f"{path} ({fingerprint})")
        else:
            report("MISSING_EVIDENCE", f"{path} (checksum unavailable: {checksum!r})")
print(f"Selected {len(selected)} fingerprint units; unresolved {len(missing)}")
for item in missing:
    report("MISSING_EVIDENCE", item)
sys.exit(1 if problems else 0)
