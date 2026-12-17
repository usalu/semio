"""📦 Compose the proven playground, stage generation and checkout owner draft."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZIP_DEFLATED, ZipFile
import json

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
playground='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts'
with ZipFile(out/'guarded-land-checkout-dec13.zip') as parent:
    manifest=json.loads(parent.read('stage.json'))
    items={path:parent.read('tree/'+path) for path in manifest['bases']}
    assert all(sha256(data).hexdigest()==manifest['outputs'][path] for path,data in items.items())
with ZipFile(out/'playground-pinned-generation-dec12-route0921-dependencies-peer.zip') as capture:
    report=json.loads(capture.read('manifest.json'))
    entry=report['effective'][playground]
    assert entry['operation']=='put'
    base=capture.read('peer/'+entry['sha256'])
    assert sha256(base).hexdigest()==entry['sha256']
    assert sha256(Path(playground).read_bytes()).hexdigest()==entry['sha256']
items[playground]=(out/'gp.ts').read_bytes()
manifest['id']='guarded-playground-checkout-dec13'
manifest['title']='Bind pinned playground preparation to guarded checkout'
manifest['bases'][playground]=entry['sha256']
manifest['outputs']={path:sha256(data).hexdigest() for path,data in items.items()}
target=out/'guarded-playground-checkout-dec13.zip'
with ZipFile(target,'x',ZIP_DEFLATED) as stage:
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
    for path,data in items.items():stage.writestr('tree/'+path,data)
print('draft sha256',sha256(target.read_bytes()).hexdigest(),json.dumps(manifest['outputs'],ensure_ascii=False))
