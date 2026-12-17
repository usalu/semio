"""🔒️ Replay the minimal worker admission edits on verified coordinator bytes."""
from difflib import SequenceMatcher
from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile

ticket, host, store = map(Path, sys.argv[1:4])
generated = ticket / '🗑️generated'
peers = {
    host / '🎫️gate/🟦️.ts': 'c0df83b7e5729a85d49d72692380e0c692a0f7df5b2d3e1f5e8865a7f0b3d541',
    host / '🧬️schema/🔣️.json': '5c3d052939049483071d30075969bfdb7590692410faaec28eddbd160978c593',
}
def digest(data):
    return sha256(data).hexdigest()

with zipfile.ZipFile(generated / 'worker-memory-admission-dec12.zip') as archive:
    manifest = json.loads(archive.read('stage.json'))
    contents = {path: archive.read('tree/' + path) for path in manifest['bases']}
for path, peer in peers.items():
    local = path.read_bytes()
    assert digest(local) == manifest['bases'][str(path)]
    authoritative = (store / 'blobs' / peer[:2] / peer).read_bytes()
    assert digest(authoritative) == peer
    result = authoritative.decode()
    original = local.decode().splitlines(keepends=True)
    edited = contents[str(path)].decode().splitlines(keepends=True)
    edits = SequenceMatcher(None, original, edited, autojunk=False).get_opcodes()
    for kind, a, b, c, d in reversed(edits):
        if kind == 'equal':
            continue
        if b-a == d-c == 1 and 'hostRequestNeverFitsV1,hostAncestorDeadlockV1' in original[a]:
            anchor = 'hostRequestNeverFitsV1,hostAncestorDeadlockV1'
            replacement = 'hostRequestNeverFitsV1,hostFloorMegabytesV1,hostAncestorDeadlockV1'
            assert original[a].replace(anchor, replacement) == edited[c]
            assert result.count(anchor) == 1
            result = result.replace(anchor, replacement, 1)
            continue
        start, end = max(0, a-1), min(len(original), b+1)
        anchor = ''.join(original[start:end])
        replacement = ''.join(original[start:a] + edited[c:d] + original[b:end])
        assert result.count(anchor) == 1, (path, anchor)
        result = result.replace(anchor, replacement, 1)
    contents[str(path)] = result.encode()
    manifest['bases'][str(path)] = peer
manifest['id'] = 'worker-memory-admission-coordinator-dec12'
output = Path(sys.argv[4]) / 'worker-memory-admission-coordinator-dec12.zip'
with zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as archive:
    for path, data in contents.items():
        archive.writestr('tree/' + path, data)
    archive.writestr('stage.json', json.dumps(manifest, ensure_ascii=False))
with zipfile.ZipFile(output) as archive:
    assert archive.testzip() is None
print(digest(output.read_bytes()))
