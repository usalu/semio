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
report = ['# Search of local scratch snapshots', '']
visited = 0
for base in [Path('.cache/scratch'), Path('.cache/boot-recovery'), Path.home() / '.l']:
    for parent, directories, _ in os.walk(base, followlinks=False):
        visited += 1
        if visited % 10000 == 0:
            print(f'{visited} directories checked', flush=True)
        directory = Path(parent)
        directories[:] = [name for name in directories if name not in {'.git', 'node_modules', 'target', '.cache'} and (base == Path.home() / '.l' or not os.path.ismount(directory / name))]
        full_root = '🧰️framework' in directories
        shortened_root = '🛍️products' in directories or '🔨️modules' in directories
        if not full_root and not shortened_root:
            continue
        if full_root:
            directories.remove('🧰️framework')
        candidates = []
        for path, hashes in targets.items():
            if full_root:
                candidates.append((directory / path, path, hashes))
            if shortened_root:
                candidates.append((directory.joinpath(*Path(path).parts[1:]), path, hashes))
        for candidate, path, hashes in candidates:
            try:
                data = candidate.read_bytes()
            except OSError:
                continue
            digest = sha256(data).hexdigest()
            if digest not in hashes:
                continue
            destination = archive / digest
            if not destination.exists():
                with destination.open('xb') as stream:
                    stream.write(data)
            report.append(f'- `{path}`: `{digest}` found at `{candidate}`')
            print(report[-1], flush=True)
report.append(f'\nChecked {visited} directories; matching files were verified by SHA-256.')
(ticket / 'snapshot-search.md').write_text('\n'.join(report) + '\n')
print(report[-1], flush=True)
