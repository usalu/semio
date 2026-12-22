from hashlib import sha256
from pathlib import Path
import os

ticket = Path(__file__).parent
targets = {}
for line in (ticket / 'pending-inventory.md').read_text().splitlines():
    if line.startswith('- unlocated: `'):
        parts = line.split('`')
        targets.setdefault(parts[1], set()).add(parts[3])
archive = ticket / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)
root = Path('/Volumes/semio-store/v1/bootstrap/code')
entries = sorted(name for name in os.listdir(root) if len(name) == 64 and all(c in '0123456789abcdef' for c in name))
checked = absent = errors = oversized = 0
matches = []
for index, name in enumerate(entries, 1):
    for path, hashes in targets.items():
        candidate = root / name / 'files' / path
        try:
            with candidate.open('rb') as stream:
                data = stream.read(8 * 1024 * 1024 + 1)
            if len(data) > 8 * 1024 * 1024:
                oversized += 1
                continue
            checked += 1
            digest = sha256(data).hexdigest()
            if digest not in hashes:
                continue
            destination = archive / digest
            if not destination.exists():
                with destination.open('xb') as stream:
                    stream.write(data)
            matches.append(f'- `{digest}`: `{candidate}`')
            print(matches[-1], flush=True)
        except FileNotFoundError:
            absent += 1
        except OSError:
            errors += 1
    if index % 25 == 0:
        print(f'{index}/{len(entries)} snapshots checked; {len(matches)} matches', flush=True)
report = ['# Bootstrap snapshot search', '', f'Examined six named paths in {len(entries)} named snapshots: {checked} files read, {absent} absent, {oversized} over 8 MiB, and {errors} read errors. Snapshots created or removed during this pass may not be represented.', '', *matches]
(ticket / 'bootstrap-search.md').write_text('\n'.join(report) + '\n')
print(report[2], flush=True)
