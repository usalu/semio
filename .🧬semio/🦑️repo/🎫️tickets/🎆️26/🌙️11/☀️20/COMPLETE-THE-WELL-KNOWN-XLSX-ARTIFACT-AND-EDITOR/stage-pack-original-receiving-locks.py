"""Generate verified per-lock graph deltas for the Pack receiving split."""
from concurrent.futures import ThreadPoolExecutor
from difflib import unified_diff
from io import BytesIO
from hashlib import sha256
from pathlib import Path
import json
import re
import sys
import tarfile
import tomllib

generated = Path(sys.argv[1]) / "🗑️generated"
stage = generated / "pack-receiving"
mode = sys.argv[2] if len(sys.argv) > 2 else "local"
assert mode in ("local", "peer")
paths = json.loads((stage / "paths.json").read_text())
package_manifest, = [name for name in paths if name.endswith("/🧳️receiving/📦️packages/🦀️rust/Cargo.toml")]
manifest = tomllib.loads((stage / paths[package_manifest]["candidate"]).read_text())
name = manifest["package"]["name"]
version = manifest["package"]["version"]
owner_name = "semio-framework-pack-json"
framework_lock = "🧰️framework/Cargo.lock"
locks = json.loads((generated / "pack-json-lock-inventory.json").read_text())
entries = re.compile(r'^\[\[package\]\]\nname = "([^"]+)"\n', re.MULTILINE)

def patch_lock(raw, path):
    before = tomllib.loads(raw)
    packages = before["package"]
    lines = list(entries.finditer(raw))
    assert len(lines) == len(packages)
    assert all(package["name"] == line.group(1) for package, line in zip(packages, lines))
    matches = [index for index, package in enumerate(packages) if package["name"] == owner_name and "source" not in package]
    if len(matches) != 1:
        return None, "facade instance is ambiguous"
    index, = matches
    owner = packages[index]
    if owner.get("version") != version or any(package["name"] == name for package in packages):
        return None, "facade version or receiving crate already differs"
    normal = set(manifest["dependencies"])
    needed = normal | (set(manifest["dev-dependencies"]) if path == framework_lock else set())
    found = {line.split(" ", 1)[0]: line for line in owner["dependencies"]}
    if not needed <= found.keys():
        return None, "lock requires independent graph reconciliation: " + ", ".join(sorted(needed - found.keys()))
    selected = sorted(found[key] for key in needed)
    updated = sorted(owner["dependencies"] + [name])
    def lines_for(values):
        return "".join(f' "{value}",\n' for value in values)
    start, stop = lines[index].start(), lines[index + 1].start()
    body = raw[start:stop]
    old = lines_for(owner["dependencies"])
    assert body.count(old) == 1
    body = body.replace(old, lines_for(updated))
    after_index = next(i for i, line in enumerate(lines) if line.group(1) > name)
    position = lines[after_index].start()
    assert stop <= position
    new = f'[[package]]\nname = "{name}"\nversion = "{version}"\ndependencies = [\n' + lines_for(selected) + "]\n\n"
    candidate = raw[:start] + body + raw[stop:position] + new + raw[position:]
    owner["dependencies"] = updated
    packages.insert(after_index, {"name": name, "version": version, "dependencies": selected})
    assert tomllib.loads(candidate) == before
    return candidate, None

def verified_peer_payload(row):
    path = row["path"]
    local = Path(path).read_bytes()
    assert sha256(local).hexdigest() == row["local"], f"local source changed: {path}"
    claim = row["store"]
    digest = claim["sha256"]
    assert re.fullmatch(r"[a-f0-9]{64}", digest)
    if row["local"] == digest:
        content = local
    else:
        original = Path("/Volumes/semio-store/v1/blobs") / digest[:2] / digest
        content = original.read_bytes()
    assert sha256(content).hexdigest() == digest and len(content) == claim["bytes"]
    return path, digest, content

peer_receipt = {}
if mode == "peer":
    fold = json.loads((generated / "pack-json-lock-peer-hashes.json").read_text())
    assert not fold["moved_heads"] and not fold["local_moved"]
    assert set(locks) == {row["path"] for row in fold["rows"]}
    with ThreadPoolExecutor(max_workers=8) as workers:
        peer_inputs = list(workers.map(verified_peer_payload, fold["rows"]))
    peer_receipt = {path: (digest, content) for path, digest, content in peer_inputs}
    assert len(peer_receipt) == len(peer_inputs)
receipt = {}
patch = []
for path in locks:
    local = Path(path)
    original = peer_receipt[path][1] if mode == "peer" else local.read_bytes()
    base = sha256(original).hexdigest()
    candidate, reason = patch_lock(original.decode(), path)
    if candidate is None:
        receipt[path] = {"base": base, "problem": reason}
        continue
    digest = sha256(candidate.encode()).hexdigest()
    diff = list(unified_diff(original.decode().splitlines(keepends=True),
        candidate.splitlines(keepends=True), "a/" + path, "b/" + path))
    assert len(diff) < 70
    patch.extend(diff)
    receipt[path] = {"base": base, "candidate": digest, "patch": sha256("".join(diff).encode()).hexdigest()}
    if mode == "local":
        assert sha256(local.read_bytes()).hexdigest() == base, f"source changed: {path}"
(stage / ("peer-locks.patch" if mode == "peer" else "locks.patch")).write_text("".join(patch))
(stage / ("peer-locks.json" if mode == "peer" else "locks.json")).write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
if mode == "peer":
    peer_archive = stage / "peer-lock-preimages.tar.gz"
    captured = {digest: content for digest, content in peer_receipt.values()}
    with tarfile.open(peer_archive, "w:gz", compresslevel=4) as archive:
        for digest, content in sorted(captured.items()):
            member = tarfile.TarInfo(digest)
            member.size = len(content)
            archive.addfile(member, BytesIO(content))
    with tarfile.open(peer_archive) as archive:
        assert set(archive.getnames()) == set(captured)
        for digest in captured:
            assert sha256(archive.extractfile(digest).read()).hexdigest() == digest
    print(json.dumps({"archive": sha256(peer_archive.read_bytes()).hexdigest(), "members": len(captured)}))
print(json.dumps({"locks": len(locks), "staged": sum("candidate" in row for row in receipt.values()),
    "reconciliation": sum("problem" in row for row in receipt.values())}))
