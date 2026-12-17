"""📦️ Join exact local-base PNG URI and list changes for a guarded native build."""
from pathlib import Path
import hashlib
import json
import sys
import zipfile

ticket=Path(sys.argv[1])
generated=ticket/'🗑️generated'
with zipfile.ZipFile(generated/'owned-paged-octets-dec12.zip') as archive:
    manifest=json.loads(archive.read('stage.json'))
    contents={name:archive.read('tree/'+name) for name in manifest['bases']}
uri=Path('🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/📄️paged.rs')
digest=lambda data:hashlib.sha256(data).hexdigest()
bases=manifest['bases']
bases[str(uri)]='f1e1f0b514ef045434d239382567c6a05dc92ce5262fc7fbaa5700621c0b2a53'
candidate=(ticket/'png-paged-uri-owned.DRAFT.rs').read_bytes()
assert digest(candidate)=='06d19a3b1d8e6c4197fec48bc21893eb563eb067b18206ae7709b314bfcb9a9c'
contents[str(uri)]=candidate
for name,base in bases.items():
    path=Path(name)
    assert (digest(path.read_bytes()) if path.exists() else None)==base,name
manifest.update(id='draw-png-source-custody-local-dec12',title='Fund Original PNG Source Reads')
out=generated/'draw-png-source-custody-local-dec12.zip'
with zipfile.ZipFile(out,'x',zipfile.ZIP_DEFLATED) as archive:
    for name,data in contents.items():
        archive.writestr('tree/'+name,data)
    archive.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(out) as archive:
    assert archive.testzip() is None
print(digest(out.read_bytes()))
