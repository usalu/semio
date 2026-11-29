"""🔏 Capture explicit source corrections in a private copy of the immutable compiler input."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import subprocess
import sys

generated = Path(__file__).resolve().parent / "🗑️generated"
active = Path("/Volumes/p3d-src")
editing = Path("/Volumes/p3d-edit")
def info(path):
    return plistlib.loads(subprocess.check_output(["diskutil","info","-plist",path]))
def digest(data):
    return hashlib.sha256(data).hexdigest()
assert active.is_mount() and editing.is_mount()
base, target = info(active), info(editing)
assert not base["Writable"] and target["Writable"] and base["DeviceIdentifier"] != target["DeviceIdentifier"]
for root in (active,editing):
    assert (root/".procedural-compiler-owner").read_text()==str(generated)
seal = json.loads((generated/"compiler-input-seal.json").read_bytes())
manifest_bytes = (generated/"compiler-input-sha256.json").read_bytes()
assert digest(manifest_bytes)==seal["manifestSha256"]
manifest = json.loads(manifest_bytes)
changes = json.loads(Path(sys.argv[1]).read_bytes())
assert isinstance(changes,dict) and changes
for relative, requested_sha in changes.items():
    src=Path(relative)
    assert not src.is_absolute() and ".." not in src.parts and src.is_file() and not src.is_symlink()
    assert src.name != "AGENTS.md" and not src.parts[0].startswith(".")
    old=active/src
    dst=editing/src
    assert len(str(dst))<=256 and str(dst.resolve()).startswith(str(editing)+"/")
    if relative in manifest:
        assert old.is_file() and not old.is_symlink() and dst.is_file() and not dst.is_symlink()
        assert digest(old.read_bytes())==manifest[relative] and digest(dst.read_bytes()) in {manifest[relative],requested_sha}
    else:
        assert not old.exists() and (not dst.exists() or digest(dst.read_bytes())==requested_sha)
    data=src.read_bytes()
    assert digest(data)==requested_sha,relative
    dst.parent.mkdir(exist_ok=True,parents=True)
    dst.write_bytes(data)
    os.chmod(dst,src.stat().st_mode & 0o777)
    assert digest(dst.read_bytes())==requested_sha
    manifest[relative]=requested_sha
output=generated/("requester-compiler-sha256.json" if sys.argv[2:] == ["requester"] else "compiler-protocol-manifest.json")
output.write_text(json.dumps(manifest,ensure_ascii=False,separators=(",",":")))
print("Captured",len(changes),"specified compiler inputs in manifest",digest(output.read_bytes()),flush=True)
