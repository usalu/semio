from hashlib import sha256
from pathlib import Path
import os
import stat
import tarfile
import time

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
generated.mkdir(parents=True, exist_ok=True)
source = Path('.cache/f/lost')
archive = generated / f'lost-snapshot-{time.time_ns()}.tar'
issues = []
added = 0

with archive.open('xb') as output:
    with tarfile.open(fileobj=output, mode='w', format=tarfile.PAX_FORMAT, dereference=False) as bundle:
        for parent, directories, filenames in os.walk(source, followlinks=False):
            for name in sorted(directories + filenames):
                path = Path(parent) / name
                try:
                    before = path.lstat()
                    if not (stat.S_ISDIR(before.st_mode) or stat.S_ISREG(before.st_mode) or stat.S_ISLNK(before.st_mode)):
                        issues.append(f'Unsupported file type: `{path}`')
                        continue
                    bundle.add(path, arcname=str(path.relative_to(source.parent)), recursive=False)
                    after = path.lstat()
                    if (before.st_size, before.st_mtime_ns, before.st_ino) != (after.st_size, after.st_mtime_ns, after.st_ino):
                        issues.append(f'Changed while archiving: `{path}`')
                    added += 1
                    if added % 1000 == 0:
                        print(f'{added} entries archived', flush=True)
                except (OSError, tarfile.TarError) as error:
                    issues.append(f'Could not archive `{path}`: {error}')
    output.flush()
    os.fsync(output.fileno())

verified = 0
with tarfile.open(archive, 'r') as bundle:
    archived = set()
    for member in bundle:
        archived.add(member.name)
        path = source.parent / member.name
        try:
            if member.isfile() or member.islnk():
                stored = sha256()
                current = sha256()
                descriptor = os.open(path, os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0))
                with bundle.extractfile(member) as saved, os.fdopen(descriptor, 'rb') as live:
                    for block in iter(lambda: saved.read(1024 * 1024), b''):
                        stored.update(block)
                    for block in iter(lambda: live.read(1024 * 1024), b''):
                        current.update(block)
                if stored.digest() != current.digest():
                    issues.append(f'Content differs after archiving: `{path}`')
                else:
                    verified += 1
            elif member.issym() and (not path.is_symlink() or os.readlink(path) != member.linkname):
                issues.append(f'Symlink differs after archiving: `{path}`')
        except OSError as error:
            issues.append(f'Could not verify `{path}`: {error}')
        if len(archived) % 1000 == 0:
            print(f'{len(archived)} archive entries checked', flush=True)
    for parent, directories, filenames in os.walk(source, followlinks=False):
        for name in directories + filenames:
            path = Path(parent) / name
            if str(path.relative_to(source.parent)) not in archived:
                issues.append(f'Not in archive at verification: `{path}`')

report = ['# Replica lost-area archive', '', f'Archive: `{archive}`', f'Archived {added} entries; verified {verified} regular file contents against the live area. Issues: {len(issues)}.', '', *[f'- {issue}' for issue in issues]]
(ticket / 'lost-archive.md').write_text('\n'.join(report) + '\n')
print(report[3], flush=True)
