from hashlib import sha256
from pathlib import Path
import os
import subprocess
import tarfile
import time

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
generated.mkdir(parents=True, exist_ok=True)
archive = generated / f'ticket-snapshot-{time.time_ns()}.tar'
names = sorted(path.name for path in ticket.iterdir() if path.name != generated.name)
with archive.open('xb') as output, (generated / 'ticket-archive.stderr').open('wb') as errors:
    result = subprocess.run(['repo', 'tools', 'exec', 'tar', '--', '-cf', '-', '-C', str(ticket), *names], stdout=output, stderr=errors)
    output.flush()
    os.fsync(output.fileno())
issues = []
checked = 0
metadata = 0
archived = set()
if result.returncode:
    issues.append(f'tar exited {result.returncode}')
else:
    with tarfile.open(archive, 'r') as bundle:
        for member in bundle:
            if not member.isfile():
                continue
            path = ticket / member.name
            if path.name.startswith('._') and not path.exists() and (path.parent / path.name[2:]).exists():
                metadata += 1
                continue
            try:
                stored, live = sha256(), sha256()
                descriptor = os.open(path, os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0))
                with bundle.extractfile(member) as saved, os.fdopen(descriptor, 'rb') as current:
                    for block in iter(lambda: saved.read(1024 * 1024), b''):
                        stored.update(block)
                    for block in iter(lambda: current.read(1024 * 1024), b''):
                        live.update(block)
                if stored.digest() != live.digest():
                    issues.append(f'content changed: `{path}`')
                checked += 1
                archived.add(member.name)
            except OSError as error:
                issues.append(f'could not compare `{path}`: {error}')
    for parent, directories, filenames in os.walk(ticket, followlinks=False):
        directories[:] = [name for name in directories if name != generated.name]
        for name in filenames:
            path = Path(parent) / name
            if path.is_file() and not path.is_symlink() and str(path.relative_to(ticket)) not in archived:
                issues.append(f'not found in archive: `{path}`')
report = ['# Ticket recovery archive', '', f'Archive: `{archive}`', f'Tar exit {result.returncode}; compared {checked} regular files with the live ticket, with {metadata} generated AppleDouble entries; issues: {len(issues)}. The generated directory was excluded, and the report itself was written after the snapshot.', '', *[f'- {item}' for item in issues]]
(ticket / 'ticket-snapshot.md').write_text('\n'.join(report) + '\n')
print(report[3])
