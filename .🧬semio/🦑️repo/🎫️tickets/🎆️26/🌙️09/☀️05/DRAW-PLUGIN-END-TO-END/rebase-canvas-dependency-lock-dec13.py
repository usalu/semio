"""🔒 Rebase the guarded Canvas dependency edges on the newer coordinator lock."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import re
import sys
import tomllib

generated=Path(__file__).parent/'🗑️generated'
parent,checksum,*destinations=sys.argv[1:]
base_path=generated/(parent+'.zip')
assert sha256(base_path.read_bytes()).hexdigest()==checksum
original_guard=generated/'wgpu-mounted-canvas-candidate-contract-dec13-peer.zip'
latest_guard=generated/'wgpu-mounted-canvas-camera-painter-contract-dec13-peer.zip'
destination=next(iter(destinations),'wgpu-mounted-canvas-current-lock-contract-dec13')
with ZipFile(base_path) as draft, ZipFile(original_guard) as prior, ZipFile(latest_guard) as fresh:
    manifest=json.loads(draft.read('stage.json'))
    capture=json.loads(fresh.read('manifest.json'))
    old,current=capture['guardFailures']['Cargo.lock']
    assert manifest['bases']['Cargo.lock']==old
    original=prior.read('peer/'+old)
    peer=fresh.read('peer/'+current)
    staged=draft.read('tree/Cargo.lock')
    assert all(sha256(data).hexdigest()==expected for data,expected in
               ((original,old),(peer,current),(staged,manifest['outputs']['Cargo.lock'])))
    entries={p:draft.read(p) for p in draft.namelist()}

def lock_packages(source):
    text=source.decode()
    starts=[m.start() for m in re.finditer(r'^\[\[package\]\]$',text,re.MULTILINE)]
    rows={}
    for start,end in zip(starts,[*starts[1:],len(text)],strict=True):
        item,=tomllib.loads(text[start:end])['package']
        identity=(item['name'],item['version'],item.get('source'))
        assert identity not in rows
        rows[identity]=(start,end,item)
    return text,rows

_,old_rows=lock_packages(original)
_,draft_rows=lock_packages(staged)
peer_text,peer_rows=lock_packages(peer)
assert old_rows.keys()==draft_rows.keys()
updates=[]
for identity,(_,_,item) in old_rows.items():
    patch=draft_rows[identity][2]
    if item==patch:continue
    for key in item.keys()|patch.keys():
        if key!='dependencies':assert item.get(key)==patch.get(key)
    addition=set(patch['dependencies'])-set(item['dependencies'])
    assert addition and set(item['dependencies']) <= set(patch['dependencies'])
    start,end,peer_item=peer_rows[identity]
    assert set(item['dependencies']) <= set(peer_item['dependencies'])
    suffix=peer_text[start:end]
    rows='\n'.join(' '+json.dumps(dependency)+',' for dependency in sorted(set(peer_item['dependencies'])|addition))
    replacement,n=re.subn(r'^dependencies = \[\n(?:[^\n]*\n)*?\]',lambda _:'dependencies = [\n'+rows+'\n]',suffix,flags=re.MULTILINE)
    assert n==1
    updates.append((start,end,replacement))
    print(identity[0],sorted(addition))
assert len(updates)==2
for start,end,replacement in sorted(updates,reverse=True):
    peer_text=peer_text[:start]+replacement+peer_text[end:]
lock=peer_text.encode()
_,result=lock_packages(lock)
assert peer_rows.keys()==result.keys()
for identity,(_,_,item) in peer_rows.items():
    actual=result[identity][2]
    if item==actual:continue
    assert set(item['dependencies']) <= set(actual['dependencies'])
manifest['id']=destination
manifest['bases']['Cargo.lock']=current
manifest['outputs']['Cargo.lock']=sha256(lock).hexdigest()
manifest['parent']={'id':parent,'sha256':checksum}
manifest['components']['coordinator-lock-base']=current
entries['stage.json']=json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
entries['tree/Cargo.lock']=lock
out=generated/(destination+'.zip')
with ZipFile(out,'w') as archive:
    for key,data in sorted(entries.items()):
        archive.writestr(ZipInfo(key),data,compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(destination,sha256(out.read_bytes()).hexdigest(),len(manifest['bases']))
