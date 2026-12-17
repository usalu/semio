"""🧹 Release superseded native test executables and retain reproduction inputs."""
from datetime import datetime
from hashlib import sha256
from pathlib import Path
import os
import stat

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
roots=('ap','viewer-paired-lane-gate','viewer-paired-parent','ep','vl','ee','pf')
limit=datetime.fromisoformat('2026-12-13T02:00:00+01:00').timestamp()
free=lambda: os.statvfs(ticket).f_bavail*os.statvfs(ticket).f_frsize
before=free()
with (ticket/'superseded-native-test-executables-dec13.md').open('x') as history:
    history.write('# Superseded Native Test Executables\n\n')
    history.write('This cleanup covers old ticket-local compiled test executables. Source inputs, source archives, sibling compiled libraries, captured fixtures and reports are preserved. The current native fixture, the composite control and the retained stage comparison stay available.\n\n')
    for root in roots:
        path=generated/root/'mounted-test'
        original=path.lstat()
        assert stat.S_ISREG(original.st_mode) and original.st_nlink==1 and original.st_mtime<limit and path.resolve()==path, path
        with path.open('rb') as binary:
            assert binary.read(4)==bytes.fromhex('cffaedfe'),path
            binary.seek(0)
            digest=sha256()
            for chunk in iter(lambda:binary.read(1024*1024),b''):
                digest.update(chunk)
            checked=os.fstat(binary.fileno())
        latest=path.lstat()
        assert (checked.st_ino,checked.st_mtime_ns,checked.st_size)==(latest.st_ino,latest.st_mtime_ns,latest.st_size),path
        history.write(f'- `{path.relative_to(ticket)}` had {checked.st_size:,} bytes and SHA-256 `{digest.hexdigest()}`.\n')
        history.flush()
        path.unlink()
    history.write(f'\nHost free space sampled before and after was {before:,} and {free():,} bytes.\n')
print(f'Host free bytes {before:,} -> {free():,}')
