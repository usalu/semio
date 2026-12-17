import hashlib
import os
import pathlib
import sys
import tomllib

workspace, overlay, lock_hash, manifest_hash, *extra = sys.argv[1:]
live = pathlib.Path(workspace)
staged = pathlib.Path(overlay) / live
lock = live / "Cargo.lock"
manifest = live / "Cargo.toml"
before = lock.read_bytes()
current_manifest = manifest.read_bytes()
digest = lambda data: hashlib.sha256(data).hexdigest()
if digest(before) != lock_hash or digest(current_manifest) != manifest_hash or (staged / "Cargo.toml").read_bytes() != current_manifest:
    raise SystemExit("live lock or manifest changed, or overlay manifest differs")
if extra:
    extra_path, extra_hash = extra
    extra_file = pathlib.Path(extra_path)
    extra_bytes = extra_file.read_bytes()
    if digest(extra_bytes) != extra_hash or (pathlib.Path(overlay) / extra_file).read_bytes() != extra_bytes:
        raise SystemExit("additional live manifest changed, or overlay differs")
after = (staged / "Cargo.lock").read_bytes()
def registry(data):
    result = {}
    for package in tomllib.loads(data.decode())["package"]:
        if package.get("source", "").startswith("registry+"):
            result.setdefault(package["name"], set()).add((package["version"], package.get("checksum")))
    return result
old, new = registry(before), registry(after)
changed = {name: (old[name], new[name]) for name in old.keys() & new.keys() if not new[name].issubset(old[name])}
if changed:
    raise SystemExit(f"registry versions or checksums changed: {changed}")
temp = pathlib.Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated") / ("lock-" + digest(after)[:16])
temp.write_bytes(after)
if lock.read_bytes() != before or manifest.read_bytes() != current_manifest or (staged / "Cargo.toml").read_bytes() != current_manifest or (extra and (extra_file.read_bytes() != extra_bytes or (pathlib.Path(overlay) / extra_file).read_bytes() != extra_bytes)):
    temp.unlink()
    raise SystemExit("live lock or manifest changed before replacement")
os.replace(temp, lock)
print(f"updated {lock}: {digest(before)} -> {digest(after)}; {len(old.keys() & new.keys())} registry package names retained their remaining pins")
