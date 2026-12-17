"""🧪 Materialize the guarded source and tested imports without touching the live tree."""
from pathlib import Path
from hashlib import sha256
import json
import sys
import zipfile

base=Path.cwd()
ram,host,repo = map(Path,sys.argv[1:4])
peer = [["📏️decision/🟦️.ts","2b3d3097367fe6b337c7bdd45a69daf9f9907f2ce446c6441975b7540015cbb8"],["🎫️gate/📖️status/🟦️.ts","84128fd47435c93ebb8c6f59d0e6083660681d5da42f351cc75566640c6d585f"],["🛡️warden/🟦️.ts","ed4dd12866774bb4ed4c083c47b477ee54486b8e768e1e172c35d570e7cde4c9"]]
changes = {}
with zipfile.ZipFile(ram/'worker-memory-admission-coordinator-dec12.zip') as archive:
    manifest=json.loads(archive.read("stage.json"))
    for path, digest in manifest['bases'].items():
        changes[Path(path)]=archive.read('tree/'+path)
    peers={Path(path):digest for path,digest in manifest['bases'].items()}
peers.update({host/name: digest for name,digest in peer})
baseline={}
for path,digest in peers.items():
    data=(repo/'blobs'/digest[:2]/digest).read_bytes()
    assert sha256(data).hexdigest()==digest
    baseline[path]=data
def materialize(shadow, replacements, path=Path('.')):
    output=shadow/path
    selected=[key for key in replacements if key.is_relative_to(path)]
    if not selected:
        output.symlink_to(base/path)
    elif path in replacements:
        output.write_bytes(replacements[path])
    else:
        output.mkdir(exist_ok=True)
        for child in (base/path).iterdir():
            materialize(shadow,replacements,child.relative_to(base))
materialize(ram/'baseline',baseline)
materialize(ram/'stage',{**baseline,**changes})
