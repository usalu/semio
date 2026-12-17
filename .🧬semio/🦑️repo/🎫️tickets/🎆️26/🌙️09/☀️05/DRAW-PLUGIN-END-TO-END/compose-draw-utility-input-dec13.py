"""📦 Compose Canvas utility input changes with the retained Draw scene."""

from hashlib import sha256
import json
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).resolve().parent / '🗑️generated'
original = generated / 'draw-canvas-frame-validation-parity-dec13.zip'
digest = lambda body: sha256(body).hexdigest()
assert digest(original.read_bytes()) == '467b6ef1f957215d65987561ffa6d475701db7dc0cfbbf93df4d225d8786e9f2'
with ZipFile(original) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}
manifest = json.loads(entries['stage.json'])
prerequisites = json.loads((generated / 'draw-point-drag-owned-apply-guards-dec13.json').read_text())
browser = json.loads((generated / 'browser-canvas-utility-input-dec13.json').read_text())
path = 'tree/' + browser['path']
assert digest(entries[path]) == browser['base']
body = browser['body'].encode()
assert digest(body) == browser['sha']
entries[path] = body
stage_id = 'draw-browser-utility-input-dec13'
title = 'Read Current Canvas Utility At Pointer Press'

if len(sys.argv) == 2:
    stage_id = 'draw-shared-utility-input-dec13'
    title = 'Validate Effective Canvas Utility Before Pointer Routing'
    with ZipFile(sys.argv[1]) as archive:
        changes = json.loads(archive.read('stage.json'))
        for path, guard in changes['bases'].items():
            entry = 'tree/' + path
            candidate = archive.read(entry)
            if path == browser['path']:
                assert digest(candidate) == browser['base'], path
                continue
            if entry in entries:
                assert manifest['bases'][path] == guard, path
                if entries[entry] == candidate:
                    continue
                assert path.endswith('/🔷️shape-fills-and-render/🦀️.rs'), path
                assert digest(entries[entry]) == '63dfb0d0a226d7914959c4dd8b7676fb334187fd9f70147cd2a60f839a0cc96b'
            else:
                manifest['bases'][path] = guard
                assert path not in prerequisites or prerequisites[path] == guard, path
            entries[entry] = candidate
else:
    assert not sys.argv[1:]

for path, guard in manifest['bases'].items():
    assert path not in prerequisites or prerequisites[path] == guard, path
    prerequisites[path] = guard
manifest.update(id=stage_id, title=title)
entries['stage.json'] = json.dumps(manifest, ensure_ascii=False).encode()
output = generated / (stage_id + '.zip')
with ZipFile(output, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(output) as archive:
    assert archive.testzip() is None
scope = json.loads((generated / 'draw-point-drag-owned-apply-scope-dec13.json').read_text())
(generated / (stage_id + '-guards.json')).write_text(json.dumps(prerequisites, ensure_ascii=False))
(generated / (stage_id + '-scope.json')).write_text(json.dumps(dict(snapshot=scope['snapshot'], paths=sorted(prerequisites)), ensure_ascii=False))
print(json.dumps(dict(sha256=digest(output.read_bytes()), sourcePaths=len(manifest['bases']), guards=len(prerequisites))))
