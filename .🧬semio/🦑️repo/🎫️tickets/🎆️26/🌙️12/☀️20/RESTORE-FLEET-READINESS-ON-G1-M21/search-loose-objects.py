from hashlib import sha256
from pathlib import Path
import os
import zlib

ticket = Path(__file__).parent
targets = {line.split('`')[3] for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
archive = ticket / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)
root = Path('.git/objects')
limit = 1024 * 1024
checked = blobs = large = errors = 0
matches = []
for index, prefix in enumerate(sorted(root.iterdir())):
    if len(prefix.name) != 2 or not prefix.is_dir() or any(c not in '0123456789abcdef' for c in prefix.name):
        continue
    try:
        entries = list(os.scandir(prefix))
    except OSError:
        errors += 1
        continue
    for entry in entries:
        if not entry.is_file(follow_symlinks=False) or len(entry.name) != 38:
            continue
        checked += 1
        try:
            decoder = zlib.decompressobj()
            raw = bytearray()
            with open(entry.path, 'rb') as stream:
                while len(raw) < limit + 128:
                    chunk = stream.read(65536)
                    if not chunk:
                        break
                    raw.extend(decoder.decompress(chunk, limit + 128 - len(raw)))
                    if decoder.eof:
                        break
            if not decoder.eof:
                large += 1
                continue
            header, data = bytes(raw).split(b'\0', 1)
            kind, size = header.split(b' ', 1)
            if kind != b'blob' or int(size) != len(data):
                continue
            blobs += 1
            digest = sha256(data).hexdigest()
            if digest not in targets:
                continue
            destination = archive / digest
            if not destination.exists():
                with destination.open('xb') as stream:
                    stream.write(data)
            matches.append(f'- `{digest}`: loose object `{prefix.name}{entry.name}`')
            print(matches[-1], flush=True)
        except (OSError, ValueError, zlib.error):
            errors += 1
    if (index + 1) % 16 == 0:
        print(f'{checked} objects checked; {len(matches)} matches', flush=True)
report = ['# Loose Git object search', '', f'Checked {checked} loose objects, including {blobs} complete blobs no larger than {limit} bytes. Skipped {large} larger or incomplete streams; {errors} reads or parses failed. Packed objects were not included.', '', *matches]
(ticket / 'loose-object-search.md').write_text('\n'.join(report) + '\n')
print(report[2], flush=True)
