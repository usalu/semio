from hashlib import sha256
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
archive = generated / 'pending-blobs'
targets = {line.split('`')[3] for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
archive.mkdir(parents=True, exist_ok=True)
checked = total = missing = 0
matches = []
outcome = 'interrupted'
with (generated / 'git-object-candidates.txt').open('rb') as candidates, (generated / 'git-object-search.stderr').open('wb') as errors:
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
            size = int(fields[2])
            if size > 1024 * 1024:
                raise ValueError(f'candidate exceeds inventory limit: {size}')
            data = process.stdout.read(size)
            if len(data) != size or process.stdout.read(1) != b'\n':
                raise EOFError('incomplete object stream')
            checked += 1
            total += size
            digest = sha256(data).hexdigest()
            if digest in targets:
                destination = archive / digest
                if not destination.exists():
                    with destination.open('xb') as stream:
                        stream.write(data)
                matches.append(f'- `{digest}`: Git object `{fields[0].decode()}`')
                targets.remove(digest)
                print(matches[-1], flush=True)
                if not targets:
                    outcome = 'all targets found'
                    break
            if checked % 25000 == 0:
                print(f'{checked} blobs, {total} bytes checked, {len(targets)} hashes remaining', flush=True)
        else:
            outcome = 'finished'
        if outcome != 'all targets found':
            outcome = f'finished, Git exit {process.wait()}'
    except (KeyboardInterrupt, EOFError, ValueError) as error:
        outcome = f'incomplete: {type(error).__name__}: {error}'
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait()
        report = ['# Git object content search', '', f'{outcome}; checked {checked} candidate blobs ({total} bytes); {missing} objects were missing. The candidate inventory omitted blobs over 1 MiB and represents the object database at inventory time.', '', *matches, '', f'Unmatched hashes: {len(targets)}.']
        (ticket / 'git-object-search.md').write_text('\n'.join(report) + '\n')
        print(report[2], flush=True)
