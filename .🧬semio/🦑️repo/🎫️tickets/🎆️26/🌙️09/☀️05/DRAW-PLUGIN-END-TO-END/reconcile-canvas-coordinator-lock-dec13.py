"""🧷 Reconcile isolated Cargo.lock package changes against the checked coordinator cut."""
from hashlib import sha256
import json
from pathlib import Path
import re
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).resolve().parent/'🗑️generated'
parent_name='wgpu-mounted-canvas-viewport-seal-candidate-dec13'
parent=generated/(parent_name+'.zip')
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='4c48effb49fd2ba1730c3202da25d0a2655a7fd96ca1f899eb2ad5891817457a'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    outputs={path:archive.read('tree/'+path) for path in manifest['bases']}
    assert all(sha256(data).hexdigest()==manifest['outputs'][path] for path,data in outputs.items())
base_sha=manifest['bases']['Cargo.lock']
with ZipFile(generated/'wgpu-mounted-canvas-dispatch-order-candidate-dec13-dependencies-peer.zip') as archive:
    old=archive.read('peer/'+base_sha)
    assert sha256(old).hexdigest()==base_sha
with ZipFile(generated/(parent_name+'-dependencies-peer.zip')) as archive:
    capture=json.loads(archive.read('manifest.json'))
    guard_failures=capture['guardFailures']
    assert list(guard_failures)==['Cargo.lock']
    before,peer_sha=guard_failures['Cargo.lock']
    assert before==base_sha
    peer=archive.read('peer/'+peer_sha)
    assert sha256(peer).hexdigest()==peer_sha

def key(package):
    return package['name'],package['version'],package.get('source')

def partition(data):
    text=data.decode()
    head,*blocks=re.split(r'(?m)(?=^\[\[package\]\]$)',text)
    document=tomllib.loads(text)
    keys=[key(package) for package in document.pop('package')]
    parsed={key(tomllib.loads(block)['package'][0]):block for block in blocks}
    assert list(parsed)==keys and len(parsed)==len(blocks)
    return head,document,parsed

ours=outputs['Cargo.lock']
head,header,ancestor=partition(old)
staged_head,staged_header,staged=partition(ours)
peer_head,peer_header,coordinator=partition(peer)
assert head==staged_head==peer_head and header==staged_header==peer_header
assert list(ancestor)==list(staged)==list(coordinator)
stage_changes={k for k in ancestor if ancestor[k]!=staged[k]}
peer_changes={k for k in ancestor if ancestor[k]!=coordinator[k]}
assert stage_changes and peer_changes and stage_changes.isdisjoint(peer_changes)
merged={k:staged[k] if k in stage_changes else coordinator[k] for k in ancestor}
lock=(head+''.join(merged.values())).encode()
_,merged_header,verified=partition(lock)
assert merged_header==header and verified==merged
assert all(verified[k]==staged[k] for k in stage_changes)
assert all(verified[k]==coordinator[k] for k in peer_changes)

name='wgpu-mounted-canvas-coordinator-lock-dec13'
outputs['Cargo.lock']=lock
manifest['bases']['Cargo.lock']=peer_sha
manifest['outputs']['Cargo.lock']=sha256(lock).hexdigest()
manifest.update(id=name,parent=dict(id=parent_name,sha256=parent_sha),
    coordinator_lock_event=capture['effective']['Cargo.lock']['hlc'])
entries={'stage.json':json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),
    **{'tree/'+path:data for path,data in outputs.items()}}
destination=generated/(name+'.zip')
with ZipFile(destination,'x') as archive:
    for path,data in sorted(entries.items()):
        archive.writestr(ZipInfo(path),data,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None and all(archive.read(path)==data for path,data in entries.items())
print(json.dumps(dict(candidate=destination.name,sha256=sha256(destination.read_bytes()).hexdigest(),
    lock=manifest['outputs']['Cargo.lock'],stage_packages=sorted(k[0] for k in stage_changes),
    coordinator_packages=sorted(k[0] for k in peer_changes),packages=len(ancestor))))
