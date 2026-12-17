"""🧷️ Stage the owned byte cursor against the exact persistent list module."""
from pathlib import Path
import hashlib
import json
import sys
import zipfile

ticket=Path(sys.argv[1])
root=Path('🧰️framework/🔨️modules/🌱️value/📋️list')
parent=root/'🦀️.rs'
child=root/'📖️original-octets/🦀️.rs'
old=parent.read_bytes()
assert not child.exists()
anchor=b'//#region '
index=old.index(anchor)
declaration='#[path = "📖️original-octets/🦀️.rs"]\nmod original_octets;\npub use original_octets::PagedByteOwnedCursor;\n\n'.encode()
files={str(parent):old[:index]+declaration+old[index:],str(child):(ticket/'paged-byte-owned-production-dec12.rs').read_bytes()}
manifest={'version':1,'id':'owned-paged-octets-dec12','lane':'agent','title':'Stream Original Paged Octets',
          'bases':{str(parent):hashlib.sha256(old).hexdigest(),str(child):None},'deletes':[]}
out=ticket/'🗑️generated'/'owned-paged-octets-dec12.zip'
with zipfile.ZipFile(out,'x',zipfile.ZIP_DEFLATED) as stage:
    for path,body in files.items():
        stage.writestr('tree/'+path,body)
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(out) as stage:
    assert stage.testzip() is None
print(hashlib.sha256(out.read_bytes()).hexdigest())
