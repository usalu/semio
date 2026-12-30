"""🧪 Exercise create-only publication and logical-parent revalidation in scratch."""

import os
from pathlib import Path
import tempfile

HERE = Path(__file__).parent


def publish(parent, data, before_publish=lambda: None):
    """🧷 Create through a held directory descriptor and revalidate the logical parent."""
    flags = os.O_RDONLY | os.O_DIRECTORY | getattr(os, 'O_NOFOLLOW', 0)
    directory = os.open(parent, flags)
    try:
        fd = os.open('stage', os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=directory)
        try:
            os.write(fd, data)
            os.fsync(fd)
            expected = os.fstat(fd)
        finally:
            os.close(fd)
        before_publish()
        try:
            os.link('stage', 'target', src_dir_fd=directory, dst_dir_fd=directory, follow_symlinks=False)
        except FileExistsError:
            return 'occupied'
        os.fsync(directory)
        current = os.open(parent, flags)
        try:
            old, new = os.fstat(directory), os.fstat(current)
            if (old.st_dev, old.st_ino) != (new.st_dev, new.st_ino): return 'parent-changed'
            target = os.open('target', os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0), dir_fd=current)
            try:
                observed = os.fstat(target)
                if (observed.st_dev, observed.st_ino) != (expected.st_dev, expected.st_ino) or os.read(target, len(data)+1) != data: return 'changed'
            finally: os.close(target)
        finally: os.close(current)
        return 'installed'
    finally: os.close(directory)


with tempfile.TemporaryDirectory(dir=HERE / '🗑️generated') as scratch:
    root = Path(scratch)
    first = root / 'a'; first.mkdir()
    assert publish(first, b'peer') == 'installed' and (first / 'target').read_bytes() == b'peer'
    second = root / 'b'; second.mkdir()
    assert publish(second, b'peer', lambda: (second / 'target').write_bytes(b'local')) == 'occupied'
    assert (second / 'target').read_bytes() == b'local'
    third = root / 'c'; third.mkdir()
    def replace_parent():
        third.rename(root / 'detached')
        third.mkdir()
        (third / 'target').write_bytes(b'other')
    assert publish(third, b'peer', replace_parent) == 'parent-changed'
    assert (third / 'target').read_bytes() == b'other'
    assert (root / 'detached' / 'target').read_bytes() == b'peer'
print('scratch create-only success, concurrent creation and parent replacement passed')
