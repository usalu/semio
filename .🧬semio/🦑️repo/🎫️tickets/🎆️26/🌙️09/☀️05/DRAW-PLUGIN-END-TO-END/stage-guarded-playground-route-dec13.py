"""📦 Compose the guarded command route and held source owners for review."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZIP_DEFLATED, ZipFile
import json

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
root='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/'
mapping={root+'📸️cut/🟦️.ts':'gd-owner.ts',root+'🎮️playground/📸️prepared/🟦️.ts':'gd-driver.ts',
 root+'🌱️birth/📨️playground-request/🟦️.ts':'gd-parser.ts',root+'🌱️birth/🧬️schema/🔣️.json':'gd-schema.json',
 root+'🌱️birth/🟦️.ts':'gd-birth.ts',root+'🟦️.ts':'gd-dev.ts',root+'🎮️playground/🟦️.ts':'gd-serve.ts'}
with ZipFile(out/'guarded-playground-checkout-dec13.zip') as parent:
    manifest=json.loads(parent.read('stage.json'))
    items={path:parent.read('tree/'+path) for path in manifest['bases']}
    assert all(sha256(data).hexdigest()==manifest['outputs'][path] for path,data in items.items())
with ZipFile(out/'guarded-playground-checkout-dec13-route0924-dependencies-peer.zip') as scope, ZipFile(out/'playground-pinned-generation-dec12-route0921-dependencies-peer.zip') as parser_scope:
    reports=[json.loads(scope.read('manifest.json')),json.loads(parser_scope.read('manifest.json'))]
    for path,name in mapping.items():
        index=next(i for i,report in enumerate(reports) if path in report['effective'])
        entry=reports[index]['effective'][path];archive=(scope,parser_scope)[index]
        assert entry['operation']=='put'
        base=archive.read('peer/'+entry['sha256'])
        assert sha256(base).hexdigest()==entry['sha256']
        manifest['bases'][path]=entry['sha256']
        items[path]=(out/name).read_bytes()
manifest['id']='guarded-playground-route-dec13'
manifest['title']='Route pinned playground stage into held preparation'
manifest['outputs']={path:sha256(data).hexdigest() for path,data in items.items()}
target=out/'guarded-playground-route-dec13.zip'
with ZipFile(target,'x',ZIP_DEFLATED) as stage:
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
    for path,data in items.items():stage.writestr('tree/'+path,data)
print('draft sha256',sha256(target.read_bytes()).hexdigest(),'paths',len(items))
