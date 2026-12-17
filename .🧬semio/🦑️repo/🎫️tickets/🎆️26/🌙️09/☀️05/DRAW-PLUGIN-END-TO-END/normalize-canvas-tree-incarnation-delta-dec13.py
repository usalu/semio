"""🪪 Normalize the composed tree witness into an exact managed-parent delta."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
parent_name = 'wgpu-mounted-canvas-managed-loan-candidate-dec13.zip'
parent_hash = '8f2ca02bc89f823d3cd784f903bbc0794c11ebdb7fd27c79cd3a5c731a45c7d6'
full_name = 'wgpu-mounted-canvas-tree-incarnation-candidate-dec13.zip'
full_hash = '1b32811a64423d731c6a4c8f2cd7de1d608d1262bdc6c5725cb2254815eed7d3'
digest = lambda b: sha256(b).hexdigest()
assert digest((out / parent_name).read_bytes()) == parent_hash
assert digest((out / full_name).read_bytes()) == full_hash
with ZipFile(out / parent_name) as parent, ZipFile(out / full_name) as full:
    p = json.loads(parent.read('stage.json'))
    f = json.loads(full.read('stage.json'))
    paths = sorted(f['bases'])
    changed = {path: full.read('tree/' + path) for path in paths if path not in p['bases'] or full.read('tree/' + path) != parent.read('tree/' + path)}
    assert len(changed) == 18
    assert set(p['bases']).issubset(f['bases'])
    assert all(len(path.encode('utf-16-le')) // 2 <= 256 for path in changed)
    bases = {path: p['bases'][path] if path in p['bases'] else f['bases'][path] for path in changed}
    assert all(f['bases'][path] == base for path, base in bases.items())
    dependencies = {path: digest(parent.read('tree/' + path)) for path in changed if path in p['bases']}
    assert all(p['outputs'][path] == value for path, value in dependencies.items())
    requires = [item for item in f.get('required', []) if item not in p.get('required', [])]
    manifest = {'version': 1, 'id': 'canvas-tree-incarnation-delta-dec13', 'lane': 'agent', 'title': 'Guard Mounted Canvas Tree Incarnation', 'parent': {'name': parent_name, 'sha256': parent_hash}, 'bases': bases, 'dependencies': dependencies, 'requires': requires}
    entries = {'stage.json': json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(), **{'tree/' + path: data for path, data in changed.items()}}
    dest = out / (manifest['id'] + '.zip')
    with ZipFile(dest, 'w') as archive:
        for name, data in sorted(entries.items()):
            archive.writestr(ZipInfo(name), data, compress_type=ZIP_DEFLATED)
    with ZipFile(dest) as archive:
        assert archive.testzip() is None
        assert all(archive.read(name) == data for name, data in entries.items())
    print('paths',len(changed),'dependencies',len(dependencies),'sha256',digest(dest.read_bytes()))
