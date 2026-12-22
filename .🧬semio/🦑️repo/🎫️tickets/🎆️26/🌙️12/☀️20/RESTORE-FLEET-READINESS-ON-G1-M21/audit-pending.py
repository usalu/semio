from collections import Counter
from hashlib import sha256
from pathlib import Path
import json
import os
import tempfile

root = Path.cwd()
records = [json.loads(line) for line in (root / '.cache/f/unpublished-edits.jsonl').read_text().splitlines()]
saved = {}
for meta in (root / '.cache/f/lost').rglob('.lost.json'):
    try:
        item = json.loads(meta.read_text())
        file = meta.parent / item['name']
        if file.is_file() and sha256(file.read_bytes()).hexdigest() == item['sha256']:
            saved.setdefault(item['sha256'], []).append(str(file.relative_to(root)))
    except (OSError, KeyError, ValueError):
        pass
targets = {item['local']['sha256'] for item in records}
for file in (root / '.cache/f/lost').rglob('*'):
    if not file.is_file() or file.name == '.lost.json':
        continue
    try:
        with file.open('rb') as stream:
            digest = sha256()
            for chunk in iter(lambda: stream.read(1024 * 1024), b''):
                digest.update(chunk)
        key = digest.hexdigest()
        if key in targets:
            saved.setdefault(key, []).append(str(file.relative_to(root)))
    except OSError:
        pass
archive = Path(__file__).parent / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)
for digest in targets:
    destination = archive / digest
    if destination.is_file() and sha256(destination.read_bytes()).hexdigest() == digest:
        saved.setdefault(digest, []).append(str(destination.relative_to(root)))
    blob = Path('/Volumes/semio-store/v1/blobs') / digest[:2] / digest
    candidates = [blob] + [root / item['path'] for item in records if item['local']['sha256'] == digest] + [root / path for path in saved.get(digest, [])]
    for candidate in candidates:
        try:
            data = candidate.read_bytes()
            if sha256(data).hexdigest() != digest:
                continue
            if not destination.exists():
                descriptor, name = tempfile.mkstemp(prefix='pending-', dir=archive)
                try:
                    with os.fdopen(descriptor, 'wb') as stream:
                        stream.write(data)
                        stream.flush()
                        os.fsync(stream.fileno())
                    try:
                        os.link(name, destination)
                    except FileExistsError:
                        pass
                finally:
                    os.unlink(name)
            if sha256(destination.read_bytes()).hexdigest() != digest:
                raise RuntimeError(f'Existing recovery copy does not match {destination}')
            saved.setdefault(digest, []).append(str(destination.relative_to(root)))
            break
        except OSError:
            pass
rows = []
for item in records:
    path = root / item['path']
    try:
        current = sha256(path.read_bytes()).hexdigest()
    except OSError:
        current = None
    digest = item['local']['sha256']
    rows.append((item['path'], digest, current, saved.get(digest, []), item['reason']))
counts = Counter('current' if current == digest else 'lost' if copies else 'unlocated' for _, digest, current, copies, _ in rows)
report = ['# Pending edit inventory', '', f'{len(rows)} recorded observations on {len({x[0] for x in rows})} paths. Verified saved files by SHA-256.', '', str(dict(counts)), '']
for path, digest, current, copies, reason in rows:
    state = 'current' if current == digest else 'lost' if copies else 'unlocated'
    report.append(f'- {state}: `{path}` local `{digest}` current `{current}` ({reason})' + (f' saved `{copies[0]}`' if copies else ''))
(Path(__file__).parent / 'pending-inventory.md').write_text('\n'.join(report) + '\n')
print(dict(counts))
