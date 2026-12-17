"""🎬 Verify runtime dispatch publication and stage invalidation while the queue is held."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-owned-boundaries-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='d996019222251c078ddd1f55fea9d6c41191e7fb0fe0cc7840d8e281d27dca13'
with ZipFile(generated/'wgpu-mounted-canvas-owned-boundaries-dec13-dispatch-base-dependencies-peer.zip') as archive:
    manifest=json.loads(archive.read('manifest.json'))
    path,=(p for p in manifest['supplemental'] if p.endswith('/⏳️pending-work-deadlines-and-spawns/🦀️.rs'))
    base=manifest['effective'][path]['sha256']
    old=archive.read('peer/'+base)
    assert sha256(old).hexdigest()==base and manifest['live'][path]==base

name='wgpu-canvas-dispatch-order-dec13'
source=old.decode()
before='        drop(queue);\n        self.0.presentation_authority.mark_scene_changed();'
after='        self.0.presentation_authority.mark_scene_changed();\n        drop(queue);'
assert source.count(before)==1
fixed=source.replace(before,after,1)

def dispatch(source):
    start=source.index('    pub fn enqueue_dispatch_on_original_caller(')
    stop=source.index('\n    fn has_lossless_capacity',start)
    return source[start:stop]

fixture=(ticket/'check-canvas-dispatch-order-dec13.rs').read_text()
body=fixture+'\nimpl RuntimeMailbox {\n'+dispatch(fixed)+'\n}\nimpl OldMailbox {\n'+dispatch(source)+'\n}\n'
with TemporaryDirectory(dir=generated,prefix='do-') as workspace:
    binary=Path(workspace)/('d.exe' if sys.platform=='win32' else 'd')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','-o',str(binary)],
        input=body,text=True,check=True)
    result=subprocess.run([str(binary),'--nocapture'],text=True,check=True,capture_output=True)
    print(result.stdout,end='')
    observed=next(tuple(map(int,line.split()[1:])) for line in result.stdout.splitlines() if line.startswith('Dispatch-order '))
    with sqlite3.connect(':memory:') as sql:
        reference=sql.execute('''with transitions(published_step,invalidated_step) as (values (1,2),(2,1))
            select published_step < invalidated_step from transitions''').fetchall()
    assert observed==tuple(row[0] for row in reference),(observed,reference)
    print('Dispatch visibility order matched SQLite',sqlite3.sqlite_version)

stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:base},dependencies={},
    requires=['prove final Canvas viewport authority against all Shell geometry mutations'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:fixed.encode()}.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
