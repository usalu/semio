"""📦 Permit only guarded Draw WGPU on the verified staged playground route."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZIP_DEFLATED, ZipFile
import json, sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
parent=out/'guarded-playground-route-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='98452f5bb16346b4d1eeb0d71111c97763f086593314e03e4ad49b444e59ff06'
schema='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    items={path:archive.read('tree/'+path) for path in manifest['bases']}
    assert all(sha256(data).hexdigest()==manifest['outputs'][path] for path,data in items.items())
source=items[schema].decode()
before='"variant": {"enum": ["s", "draw"]}, "renderer": {"const": "react"}'
after='"variant": {"enum": ["s", "draw"]}, "renderer": {"enum": ["react", "wgpu"]}'
assert source.count(before)==1
source=source.replace(before,after,1)
before='''          "then": {
            "properties": {"variant": {"enum": ["generation3d", "raster"]}}
          }'''
after='''          "then": {
            "anyOf": [
              {"properties": {"variant": {"enum": ["generation3d", "raster"]}}},
              {"required": ["guardedStage"], "properties": {"variant": {"const": "draw"}}}
            ]
          }'''
assert source.count(before)==1
source=source.replace(before,after,1)
json.loads(source)
items[schema]=source.encode()
manifest['id']='guarded-wgpu-route-dec13'
manifest['title']='Admit held Draw WGPU playground source'
manifest['outputs']={path:sha256(data).hexdigest() for path,data in items.items()}
target=out/'guarded-wgpu-route-dec13.zip'
if '--test-source' not in sys.argv:
    with ZipFile(target,'x',ZIP_DEFLATED) as stage:
        stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
        for path,data in items.items():stage.writestr('tree/'+path,data)
(out/'gd-wgpu-schema.json').write_text(source)
print('draft sha256',sha256(target.read_bytes()).hexdigest() if target.exists() else 'not-written','schema sha256',sha256(items[schema]).hexdigest())
