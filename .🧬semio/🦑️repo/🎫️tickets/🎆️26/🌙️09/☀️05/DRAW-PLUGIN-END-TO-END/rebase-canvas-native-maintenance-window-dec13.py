"""🪢 Rebase only the tested native maintenance delta onto the mounted candidate."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

out=Path(__file__).parent/'🗑️generated'
name='wgpu-canvas-native-maintenance-window-dec13'
sources={
    'old':('wgpu-mounted-canvas-candidate-source-dec13','10a4581fc59a51f7db0ba679bba2a61cfe5d9f6c21d0ec0ed18e75b5f4516e56'),
    'native':('wgpu-canvas-native-maintenance-integrated-dec13','6dd4ecff0afa3836c2681e340d4845dbd81ac67748ed676149543564b927ea2c'),
    'current':('wgpu-mounted-canvas-candidate-window-contract-dec13','dcd9ca4fa4e7ca7bb6bcc3abd40ef38da00dc7400d2d21d34012c798a7113378'),
}

def read(key):
    source,checksum=sources[key]
    file=out/(source+'.zip')
    assert sha256(file.read_bytes()).hexdigest()==checksum
    with ZipFile(file) as archive:
        manifest=json.loads(archive.read('stage.json'))
        data={path[5:]:archive.read(path) for path in archive.namelist() if path.startswith('tree/')}
        assert set(data)==set(manifest['outputs'])
        assert all(sha256(body).hexdigest()==manifest['outputs'][path] for path,body in data.items())
        return manifest,data

old,_=read('old')
native,native_data=read('native')
current,_=read('current')
parents={**native['bases'],**native['independent_bases']}
assert len(native['independent_bases'])==4
delta={p:body for p,body in native_data.items() if old['outputs'].get(p)!=native['outputs'][p]}
assert len(delta)==8
assert len(set(delta)-parents.keys())==1
index=dict(version=1,id=name,lane='agent',parent=dict(name=sources['current'][0]+'.zip',sha256=sources['current'][1]),
           bases={},dependencies={},requires=['original frame native raster service handoff'])
for path in delta:
    assert len(path.encode('utf-16-le'))//2<=256
    assert old['outputs'].get(path)==current['outputs'].get(path),path
    if path in current['bases']:
        assert current['bases'][path]==parents[path]
        index['dependencies'][path]=current['outputs'][path]
    index['bases'][path]=parents.get(path)
entries={'stage.json':json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),
         **{'tree/'+p:body for p,body in delta.items()}}
rust=[body.decode() for p,body in delta.items() if p.endswith('.rs')]
parse='\n'.join(f'mod stage_{i} {{\n{text}\n}}' for i,text in enumerate(rust))
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],
               input=parse,text=True,check=True)
archive=out/(name+'.zip')
with ZipFile(archive,'w') as stage:
    for key,body in sorted(entries.items()):
        stage.writestr(ZipInfo(key),body,compress_type=ZIP_DEFLATED)
with ZipFile(archive) as stage:
    assert stage.testzip() is None
print(name,sha256(archive.read_bytes()).hexdigest(),len(delta))
