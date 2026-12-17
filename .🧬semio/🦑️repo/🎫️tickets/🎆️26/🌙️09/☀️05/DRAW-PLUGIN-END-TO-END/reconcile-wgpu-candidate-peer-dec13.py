"""🔄 Carry the WGPU draft forward from the captured peer overlay and lockfile."""

from hashlib import sha256
import json
from pathlib import Path
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).resolve().parent / '🗑️generated'
original = generated / 'wgpu-shared-frame-dec13.zip'
capture = generated / 'wgpu-utility-input-peer-dec13.zip'
digest = lambda body: sha256(body).hexdigest()
assert digest(original.read_bytes()) == '8386b8c73aa9997fffd3b2a4a92d5ca07ac601f894743eeb81b3b9d72131d4f1'
assert digest(capture.read_bytes()) == 'bf221c4b1a02da1c7a2cd64582951620df07551fe664aa6a0dc6a078ed09b563'
with ZipFile(original) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}
manifest = json.loads(entries['stage.json'])
gestures, = (name for name in manifest['bases'] if name.endswith('/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs'))
old_helper = '    let layers: Vec<CanvasLayer> = serde_json::from_str(scene.canvas_2d.as_ref()?.layers_json.as_str()).ok()?;'
peer_helper = '    let layers: Vec<CanvasLayer> = serde_json::from_str(&scene.canvas_2d.as_ref()?.folded_layers_json()).ok()?;'
with ZipFile(capture) as archive:
    snapshot = json.loads(archive.read('manifest.json'))
    rows = dict(snapshot['entries'])
    rows.update((row['path'], row) for row in sorted(snapshot['matches'], key=lambda row: row['hlc']))
    old_digest = manifest['bases'][gestures]
    assert snapshot['live'][gestures] == old_digest
    index = sorted(snapshot['live']).index(gestures)
    old_gestures = archive.read(f'live/{index}')
    assert digest(old_gestures) == old_digest and old_gestures.count(old_helper.encode()) == 1
    peer_digest = rows[gestures]['sha256']
    peer_gestures = archive.read('peer/' + peer_digest)
    assert digest(peer_gestures) == peer_digest
    assert old_gestures.replace(old_helper.encode(), peer_helper.encode()) == peer_gestures
    lock_digest = rows['Cargo.lock']['sha256']
    lock_bytes = archive.read('peer/' + lock_digest)
    assert digest(lock_bytes) == lock_digest

path = 'tree/' + gestures
candidate = entries[path].decode()
def replace(body, old, new):
    """🎯 Require a unique anchored replacement."""
    assert body.count(old) == 1, old
    return body.replace(old, new)

candidate = replace(candidate, '''    if canvas.snapshot.is_some() {
        return serde_json::from_str(&canvas.layers_json).unwrap_or_default();
    }''', '''    if canvas.snapshot.is_some() {
        return serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default();
    }''')
candidate = replace(candidate, '            let committed = serde_json::from_str(&canvas.layers_json).unwrap_or_default();',
                    '            let Ok(committed) = serde_json::from_str(&canvas.layers_json) else { return Vec::new() };')
entries[path] = candidate.encode()
manifest['bases'][gestures] = peer_digest

lock = lock_bytes.decode()
start = lock.index('name = "semio-renderer-wgpu-scene-state"\n')
end = lock.index('\n[[package]]', start)
section = lock[start:end]
section = replace(section, ' "semio-ui-retained-tree",\n', ' "semio-ui-retained-tree",\n "semio-ui-scene",\n')
updated = lock[:start] + section + lock[end:]
expected = tomllib.loads(lock)
entry, = (row for row in expected['package'] if row['name'] == 'semio-renderer-wgpu-scene-state')
entry['dependencies'].append('semio-ui-scene')
entry['dependencies'].sort()
assert tomllib.loads(updated) == expected
entries['tree/Cargo.lock'] = updated.encode()
manifest['bases']['Cargo.lock'] = lock_digest

title = 'Reconcile the WGPU Frame Validation Draft'
stage = 'wgpu-shared-frame-reconciled-dec13'
manifest.update(id=stage, title=title)
entries['stage.json'] = json.dumps(manifest, ensure_ascii=False).encode()
output = generated / (stage + '.zip')
with ZipFile(output, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(output) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=digest(output.read_bytes()), locked=digest(entries['tree/Cargo.lock']), resolver=digest(entries[path]))))
