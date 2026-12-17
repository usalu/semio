"""🧷️ Append the shared reader and write the coordinated raster source adaptation."""
from pathlib import Path
import hashlib
import json
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
inputs=generated/'draw-png-batched-encoder-coordinator-dec12.zip'
target=generated/'draw-png-raster-reader-dec12.zip'
source=Path('🧰️framework/🔨️modules/🔲️pixels/♻️retirement/🖼️image/🦀️.rs')
source_base='ada56edb9553fb948584b1f1823a6d6ff6ac8fd0d2df2b1a02c32644393acde6'
digest=lambda data:hashlib.sha256(data).hexdigest()
with zipfile.ZipFile(inputs) as old:
    manifest=json.loads(old.read('stage.json'))
    contents={name:old.read('tree/'+name) for name in manifest['bases']}
with zipfile.ZipFile(generated/'png-production-closure-bases.zip') as archive:
    evidence=json.loads(archive.read('manifest.json'))
    source_record=evidence['entries'].get(str(source),{})
    for event in sorted(evidence['matches'],key=lambda item:item['hlc']):
        if event['path']==str(source):
            source_record=event
    assert source_record['sha256']==source_base
    body=archive.read('peer/'+source_base)
assert digest(body)==source_base
anchor=b'impl crate::png_encoding::PagedPngRasterSource for PagedRasterLease'
assert body.count(anchor)==1
contents[str(source)]=body.split(anchor,1)[0]+(ticket/'png-raster-read-cursor-dec12.rs').read_bytes()
parent=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs')
child=parent.parent/'🔭️shared-reader/🦀️.rs'
assert not child.exists()
parent_anchor=b'pub use append_octets::PagedByteOwnedAppend;\n'
assert contents[str(parent)].count(parent_anchor)==1
declaration='#[path = "🔭️shared-reader/🦀️.rs"]\nmod shared_reader;\npub use shared_reader::{SharedPagedListReader, StablePagedListField};\n'.encode()
contents[str(parent)]=contents[str(parent)].replace(parent_anchor,parent_anchor+declaration,1)
contents[str(child)]=(ticket/'paged-shared-reader-dec12.rs').read_bytes()
manifest['bases'].update({str(source):source_base,str(child):None})
manifest.update(id='draw-png-raster-reader-dec12',title='Resume Immutable PNG Raster Source Reads')
with zipfile.ZipFile(target,'x',zipfile.ZIP_DEFLATED) as stage:
    for name,payload in contents.items():
        stage.writestr('tree/'+name,payload)
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(target) as stage:
    assert stage.testzip() is None
print(digest(target.read_bytes()))
