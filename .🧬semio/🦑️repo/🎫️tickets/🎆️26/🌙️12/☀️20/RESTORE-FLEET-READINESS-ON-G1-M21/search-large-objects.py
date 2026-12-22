from hashlib import sha256
from pathlib import Path
import os
import subprocess
import tempfile

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
archive = generated / 'pending-blobs'
targets = {line.split('`')[3] for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
archive.mkdir(parents=True, exist_ok=True)
checked = total = missing = 0
matches = []
outcome = 'interrupted'
next_progress = 1024 ** 3

def preserve(oid, expected):
    descriptor, name = tempfile.mkstemp(prefix='object-', dir=generated)
    try:
        digest = sha256()
        with os.fdopen(descriptor, 'wb') as output:
            child = subprocess.Popen(['repo', 'tools', 'exec', 'git', '--', 'cat-file', 'blob', oid], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            for block in iter(lambda: child.stdout.read(1024 * 1024), b''):
                digest.update(block)
                output.write(block)
            if child.wait() != 0 or digest.hexdigest() != expected:
                raise ValueError(f'could not verify object {oid}')
        destination = archive / expected
        try:
            os.link(name, destination)
        except FileExistsError:
            existing = sha256()
            with destination.open('rb') as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b''):
                    existing.update(block)
            if existing.hexdigest() != expected:
                raise ValueError(f'existing recovery copy is corrupt: {destination}')
    finally:
        os.unlink(name)

with (generated / 'git-large-candidates.txt').open('rb') as candidates, (generated / 'git-large-search.stderr').open('wb') as errors:
    process = subprocess.Popen(['repo', 'tools', 'exec', 'git', '--', 'cat-file', '--batch'], stdin=candidates, stdout=subprocess.PIPE, stderr=errors)
    try:
        while True:
            header = process.stdout.readline()
            if not header:
                break
            fields = header.split()
            if len(fields) == 2 and fields[1] == b'missing':
                missing += 1
                continue
            if len(fields) != 3 or fields[1] != b'blob' or not fields[2].isdigit():
                raise ValueError(f'unexpected object header {header[:120]!r}')
            remaining = int(fields[2])
            digest = sha256()
            while remaining:
                block = process.stdout.read(min(1024 * 1024, remaining))
                if not block:
                    raise EOFError('incomplete object stream')
                digest.update(block)
                remaining -= len(block)
                total += len(block)
                if total >= next_progress:
                    print(f'{checked} blobs, {total} bytes checked, {len(targets)} hashes remaining', flush=True)
                    next_progress = total + 1024 ** 3
            if process.stdout.read(1) != b'\n':
                raise EOFError('missing object separator')
            checked += 1
            found = digest.hexdigest()
            if found in targets:
                oid = fields[0].decode()
                preserve(oid, found)
                matches.append(f'- `{found}`: Git object `{oid}`')
                targets.remove(found)
                print(matches[-1], flush=True)
                if not targets:
                    outcome = 'all targets found'
                    break
        if outcome != 'all targets found':
            outcome = f'finished, Git exit {process.wait()}'
    except (KeyboardInterrupt, EOFError, OSError, ValueError) as error:
        outcome = f'incomplete: {type(error).__name__}: {error}'
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait()
        report = ['# Large Git object content search', '', f'{outcome}; checked {checked} candidate blobs ({total} bytes); {missing} objects were missing. The inventory includes blobs larger than 1 MiB present at inventory time.', '', *matches, '', f'Unmatched hashes: {len(targets)}.']
        (ticket / 'git-large-search.md').write_text('\n'.join(report) + '\n')
        print(report[2], flush=True)
