"""📦️ Combine the guarded worker memory changes into one exact-base stage."""
import hashlib
import json
from pathlib import Path
import re
import sys
import zipfile

ticket = Path(sys.argv[1])
generated = ticket / '🗑️generated'
input_archive = generated / 'host-warden-admission-stage-dec12.zip'
output_archive = generated / 'worker-memory-admission-dec12.zip'

def digest(data):
    return hashlib.sha256(data).hexdigest()

with zipfile.ZipFile(input_archive) as source:
    manifest = json.loads(source.read('stage.json'))
    contents = {path: source.read('tree/' + path) for path in manifest['bases']}
for path, base in manifest['bases'].items():
    assert digest(Path(path).read_bytes()) == base, path

patch = (generated / 'remote-static-fit.patch').read_text(encoding='utf-8')
for block in patch.split('--- a/')[1:]:
    path = block.splitlines()[0]
    data = Path(path).read_bytes()
    manifest['bases'][path] = digest(data)
    updated = data.decode()
    for chunk in re.split(r'^@@.*\n', block, flags=re.M)[1:]:
        before = ''.join(row[1:] for row in chunk.splitlines(keepends=True) if row.startswith((' ', '-')))
        after = ''.join(row[1:] for row in chunk.splitlines(keepends=True) if row.startswith((' ', '+')))
        assert before and updated.count(before) == 1, path
        updated = updated.replace(before, after, 1)
    contents[path] = updated.encode()

manifest.update(id='worker-memory-admission-dec12', title='Bound Worker Memory Admission')
with zipfile.ZipFile(output_archive, 'x', zipfile.ZIP_DEFLATED) as stage:
    for path, data in contents.items():
        stage.writestr('tree/' + path, data)
    stage.writestr('stage.json', json.dumps(manifest, ensure_ascii=False))
with zipfile.ZipFile(output_archive) as stage:
    assert stage.testzip() is None
print(digest(output_archive.read_bytes()))
