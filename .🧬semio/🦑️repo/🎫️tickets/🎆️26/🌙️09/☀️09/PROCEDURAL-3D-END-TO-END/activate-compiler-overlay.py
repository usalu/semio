"""🔏 Activate the verified cancellation source image with the same compiler paths and cache identities."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import subprocess

generated=Path(__file__).resolve().parent/"🗑️generated"
source=Path("/Volumes/p3d-src")
edit=Path("/Volumes/p3d-edit")
parent=generated/"compiler-extended.sparseimage"
updated=generated/"compiler-protocol.sparseimage"
manifest=generated/"compiler-protocol-manifest.json"
changes=json.loads((generated/"compiler-protocol-changes.json").read_bytes())
hashes=json.loads(manifest.read_bytes())
def digest(b):
    return hashlib.sha256(b).hexdigest()
def command(*args):
    subprocess.run(args,check=True)
def mount(image):
    command("hdiutil","attach","-readonly","-nobrowse","-owners","off","-mountpoint",str(source),str(image))
def inspect(root):
    return plistlib.loads(subprocess.check_output(["diskutil","info","-plist",root]))
assert source.is_mount() and edit.is_mount() and parent.is_file() and updated.is_file()
for root in (source,edit):
    assert (root/".procedural-compiler-owner").read_text()==str(generated)
assert not inspect(source)["Writable"] and inspect(edit)["Writable"]
for path,sha in changes.items():
    assert digest((edit/path).read_bytes())==sha==hashes[path],path
previous=(generated/"compiler-input-seal.json").read_bytes()
original=(generated/"compiler-input-sha256.json").read_bytes()
assert digest(original)==json.loads(previous)["manifestSha256"]
for path,sha in json.loads(original).items():
    if path not in changes: assert hashes[path]==sha
assert set(hashes)==set(json.loads(original))|set(changes)
command("hdiutil","detach",str(edit))
command("hdiutil","detach",str(source))
try:
    mount(updated)
    assert not inspect(source)["Writable"]
    for path,sha in changes.items():assert digest((source/path).read_bytes())==sha
except BaseException:
    if source.is_mount():command("hdiutil","detach",str(source))
    mount(parent)
    raise
(generated/"compiler-input-capacity-seal.json").write_bytes(previous)
(generated/"compiler-input-capacity-manifest.json").write_bytes(original)
record=dict(version=1,sourceRoot=str(source),manifestSha256=digest(manifest.read_bytes()),files=len(hashes),readOnly=True)
temp=generated/"compiler-protocol-next-seal.json"
temp.write_text(json.dumps(record,indent=2)+'\n')
os.replace(manifest,generated/"compiler-input-sha256.json")
os.replace(temp,generated/"compiler-input-seal.json")
print("Activated",len(changes),"corrections",record,flush=True)
