"""📦️ Combine the shared source and destination cursors into the coordinated PNG encoder stage."""
from pathlib import Path
import hashlib
import json
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
input_archive=generated/'draw-png-raster-reader-dec12.zip'
output_archive=generated/'draw-png-resumable-raster-dec12.zip'
def digest(data):
    return hashlib.sha256(data).hexdigest()
with zipfile.ZipFile(input_archive) as source:
    manifest=json.loads(source.read('stage.json'))
    contents={name:source.read('tree/'+name) for name in manifest['bases']}
path='🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️work/📄️paged.rs'
assert manifest['bases'][path]=='a2014f289897cf3873cd4a5ccd15de7eaa06b58dc9d671a193487eda86900f4b'
assert digest(contents[path]).startswith('35970a5f')
worker=(ticket/'png-paged-encode-owned-append-dec12.rs').read_bytes()
assert digest(worker)=='8cfcf5023072a4205d97beac3827cfb29974b46d9c3f8b1eacc62c9528ae0eef'
contents[path]=worker.replace('Paged RGBA custody and the depth of each indexed byte lookup.'.encode(),
                              'Paged RGBA custody with a resumable read of the original byte.'.encode(),1)
manifest.update(id='draw-png-resumable-raster-dec12',title='Resume Raster PNG Reads and Appends')
with zipfile.ZipFile(output_archive,'x',zipfile.ZIP_DEFLATED) as stage:
    for name,payload in contents.items():
        stage.writestr('tree/'+name,payload)
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(output_archive) as stage:
    assert stage.testzip() is None
print(digest(output_archive.read_bytes()))
