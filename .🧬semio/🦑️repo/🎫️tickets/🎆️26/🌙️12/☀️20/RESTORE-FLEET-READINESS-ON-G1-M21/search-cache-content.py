from hashlib import sha256
from pathlib import Path
import os
import tempfile

ticket = Path(__file__).parent
targets = {}
for line in (ticket / 'pending-inventory.md').read_text().splitlines():
    if line.startswith('- unlocated: `'):
        parts = line.split('`')
        targets.setdefault(Path(parts[1]).name, set()).add(parts[3])
archive = ticket / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)
roots = [Path.home() / '.l', Path('.cache/scratch'), Path('.cache/boot-recovery'), Path('.cache/f/code'), Path('.🧬semio/🦑️repo/⚡️cache/implementation')]
visited = checked = skipped = errors = 0
matches = []
for root in roots:
    if not root.is_dir():
        continue
    print(f'Searching {root}', flush=True)
    for parent, directories, filenames in os.walk(root, followlinks=False):
        visited += 1
        directory = Path(parent)
        directories[:] = [name for name in directories if name not in {'.git', 'node_modules', 'target', '.cache'} and (root == Path.home() / '.l' or not os.path.ismount(directory / name))]
        for name in set(filenames) & targets.keys():
            path = directory / name
            try:
                descriptor = os.open(path, os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0))
                with os.fdopen(descriptor, 'rb') as stream:
                    data = stream.read(8 * 1024 * 1024 + 1)
                if len(data) > 8 * 1024 * 1024:
                    skipped += 1
                    continue
                checked += 1
                digest = sha256(data).hexdigest()
                if digest not in targets[name]:
                    continue
                destination = archive / digest
                if not destination.exists():
                    fd, temp = tempfile.mkstemp(prefix='cache-', dir=archive)
                    try:
                        with os.fdopen(fd, 'wb') as output:
                            output.write(data)
                            output.flush()
                            os.fsync(output.fileno())
                        try:
                            os.link(temp, destination)
                        except FileExistsError:
                            pass
                    finally:
                        os.unlink(temp)
                if sha256(destination.read_bytes()).hexdigest() != digest:
                    raise ValueError(f'Invalid recovery copy: {destination}')
                matches.append(f'- `{digest}`: `{path}`')
                print(matches[-1], flush=True)
            except OSError:
                errors += 1
        if visited % 10000 == 0:
            print(f'{visited} directories, {checked} candidate files, {len(matches)} matches', flush=True)
report = ['# Local cache content search', '', f'Checked {visited} directories and {checked} matching filenames; skipped {skipped} files above 8 MiB and encountered {errors} read errors. Excluded Git, dependency, target and nested cache directories; symlinks were not followed.', '', *matches]
(ticket / 'cache-content-search.md').write_text('\n'.join(report) + '\n')
print(report[2], flush=True)
