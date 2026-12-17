"""📦️ Stage the funded PNG reader and writer on the verified coordinator URI base."""
from pathlib import Path
import hashlib
import json
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
input_archive=generated/'owned-paged-octets-tested-dec12.zip'
output_archive=generated/'draw-png-source-and-output-coordinator-dec12.zip'
coord=generated/'png-uri-custody-coordinator-dec12.zip'
uri=Path('🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/📄️paged.rs')
digest=lambda data:hashlib.sha256(data).hexdigest()
with zipfile.ZipFile(input_archive) as archive:
    manifest=json.loads(archive.read('stage.json'))
    contents={name:archive.read('tree/'+name) for name in manifest['bases']}
with zipfile.ZipFile(coord) as archive:
    evidence=json.loads(archive.read('manifest.json'))
    events=[row for row in evidence['matches'] if row['path']==str(uri)]
    base=max(events,key=lambda row:row['hlc'])['sha256']
    coordinated=archive.read('peer/'+base)
    assert digest(coordinated)==base
    assert b'pub struct PagedPngUriWork{' in coordinated
    assert b'push_reserved_effect' in coordinated
parent, = [name for name,base in manifest['bases'].items() if base is not None]
base=manifest['bases'][parent]
assert digest(Path(parent).read_bytes())==base
assert evidence['entries'][parent]['sha256']==base
append=Path(parent).parent/'✍️original-octets/🦀️.rs'
assert not append.exists()
line=b'pub use original_octets::PagedByteOwnedCursor;\n'
assert contents[parent].count(line)==1
contents[parent]=contents[parent].replace(line,line+'#[path = "✍️original-octets/🦀️.rs"]\nmod append_octets;\npub use append_octets::PagedByteOwnedAppend;\n'.encode())
contents[str(append)]=(ticket/'paged-byte-owned-append-dec12.rs').read_bytes()
assert digest(contents[str(append)])=='00267ff55421d03bfc6328f1bcf8eb6445600dd595fcdf4f52d824836acabcc6'
contents[str(uri)]=(ticket/'png-paged-uri-coordinator-dec12.rs').read_bytes()
assert b'mod tests;' in contents[str(uri)]
manifest['bases'].update({str(append):None,str(uri):digest(coordinated)})
tests=str(uri.parent/'🧪️tests/🦀️.rs')
with zipfile.ZipFile(generated/'png-uri-caller-coordinator-dec12.zip') as archive:
    evidence=json.loads(archive.read('manifest.json'))
    rows=[row for row in evidence['matches'] if row['path']==tests]
    test_base=max(rows,key=lambda row:row['hlc'])['sha256'] if rows else evidence['entries'][tests]['sha256']
    test=archive.read('peer/'+test_base)
assert digest(test)==test_base
forward=b'effect::with_effect(grant,1<<20,&mut None,|e|work.advance(4096,e))'
assert test.count(forward)==2
contents[tests]=test.replace(forward,b'effect::with_effect(grant,1,&mut None,|e|work.advance(4096,e))')
manifest['bases'][tests]=test_base

manifest.update(id='draw-png-source-and-output-coordinator-dec12',title='Fund Original PNG Input and Output Pages')
with zipfile.ZipFile(output_archive,'x',zipfile.ZIP_DEFLATED) as archive:
    for name,data in contents.items():
        archive.writestr('tree/'+name,data)
    archive.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(output_archive) as archive:
    assert archive.testzip() is None
print(digest(output_archive.read_bytes()))
