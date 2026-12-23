"""🔏 Add missing generated sources to a verified native compiler image using their compiler witnesses."""
from pathlib import Path
import hashlib
import json
import os
import plistlib
import shutil
import subprocess

generated = Path(__file__).resolve().parent / "🗑️generated"
volume = Path("/Volumes/p3d-src")
manifest_path = generated/"compiler-input-sha256.json"
seal_path = generated/"compiler-input-seal.json"
seal = json.loads(seal_path.read_bytes())
manifest = json.loads(manifest_path.read_bytes())
assert hashlib.sha256(manifest_path.read_bytes()).hexdigest() == seal["manifestSha256"]
assert volume.is_mount() and (volume/".procedural-compiler-owner").read_text() == str(generated)
info = plistlib.loads(subprocess.check_output(["diskutil","info","-plist",volume]))
assert info["Writable"]
expected = json.loads((generated/"compiler-input-required-ignored.json").read_bytes())
witnesses = json.loads((generated/"native-source-digests.json").read_bytes())
for relative in expected:
    src = Path(relative)
    dst = volume/relative
    assert not src.is_absolute() and ".." not in src.parts and src.is_file() and not src.is_symlink()
    assert relative not in manifest and not dst.exists() and len(str(dst)) <= 256
    data = src.read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    assert any(w["path"] == relative and w["sha256"] == sha for w in witnesses)
    dst.parent.mkdir(exist_ok=True, parents=True)
    dst.write_bytes(data)
    shutil.copystat(src,dst)
    assert hashlib.sha256(dst.read_bytes()).hexdigest()==sha
    manifest[relative] = sha
for p in [manifest_path, seal_path]:
    shutil.copy2(p,p.with_suffix(".original.json"))
next_manifest = generated/"compiler-input-extended-manifest.json"
next_manifest.write_text(json.dumps(manifest,ensure_ascii=False,separators=(",",":")))
print("Original verified files",seal["files"],"additional compiler inputs",len(expected),flush=True)
