"""📦 Compose the guarded generation reader and matching checkout owner for review."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZIP_DEFLATED, ZipFile
import contextlib, io, json, runpy, sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
land=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts')
schema=land.parent/'🧬️schema/🔣️.json'
checkout=Path('🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts')
def render(script,args):
    result=io.StringIO(); previous=sys.argv
    try:
        sys.argv=[str(ticket/script),*args]
        with contextlib.redirect_stdout(result): runpy.run_path(sys.argv[0],run_name='__main__')
    finally: sys.argv=previous
    return result.getvalue().encode()
with ZipFile(out/'playground-pinned-generation-dec12-land0919-dependencies-peer.zip') as capture:
    report=json.loads(capture.read('manifest.json'))
    bases={}
    for path in (land,schema,checkout):
        entry=report['effective'][str(path)]
        assert entry['operation']=='put'
        data=capture.read('peer/'+entry['sha256'])
        assert sha256(data).hexdigest()==entry['sha256']
        bases[str(path)]=entry['sha256']
    assert bases[str(land)]==sha256(land.read_bytes()).hexdigest()
    assert bases[str(schema)]==sha256(schema.read_bytes()).hexdigest()
    assert bases[str(checkout)]=='cc2cb120a205c458c81fdb0ef16e26d6fc0a759ee05e0cd2b403b47eb42b56ff'
items={str(land):render('stage-land-generation-dec12.py',[str(land),'--source']),
       str(schema):render('stage-land-generation-dec12.py',[str(land),'--schema']),
       str(checkout):render('stage-guarded-checkout-payload-verify-dec13.py',['--source'])}
manifest={'version':1,'id':'guarded-land-checkout-dec13','lane':'agent',
          'title':'Bind pinned stage outputs to held checkout','bases':bases,'deletes':[],
          'outputs':{path:sha256(data).hexdigest() for path,data in items.items()}}
target=out/'guarded-land-checkout-dec13.zip'
with ZipFile(target,'x',ZIP_DEFLATED) as stage:
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
    for path,data in items.items():stage.writestr('tree/'+path,data)
print('draft sha256',sha256(target.read_bytes()).hexdigest(),json.dumps(manifest['outputs'],ensure_ascii=False))
