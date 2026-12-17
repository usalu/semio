import json
import os
import plistlib
import stat
import subprocess
import sys
import time
from pathlib import Path


home = Path.home().resolve(strict=True)
workspace = Path(__file__).resolve().parents[7]
policy_path = workspace / '🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🔣️.json'
old = home / '.lv.asif'
active = home / '.lv.sparseimage'
mount = home / '.lv'
lock = home / '.lv.lock'
expected_inode = 183693724
expected_blocks = 54398880


def verify_overlay():
    policy = json.loads(policy_path.read_bytes())
    if (policy['directory'], policy['image'], policy['lock']) != (mount.name, active.name, lock.name):
        raise RuntimeError('Current overlay owner does not select the expected backing')
    images = plistlib.loads(subprocess.check_output(['/usr/bin/hdiutil', 'info', '-plist'], timeout=10))['images']
    serving = [row['image-path'] for row in images if any(
        item.get('mount-point') == str(mount) for item in row.get('system-entities', [])
    )]
    if serving != [str(active)] or any(row['image-path'] == str(old) for row in images):
        raise RuntimeError('The detached predecessor and mounted current backing were not verified')
    root = os.lstat(mount)
    if not stat.S_ISDIR(root.st_mode) or root.st_dev == home.stat().st_dev:
        raise RuntimeError('Mounted overlay device required')
    for marker in policy['markers']:
        if (mount / marker['path']).read_text() != marker['text']:
            raise RuntimeError('Mounted overlay marker mismatch')
    readers = subprocess.run(['/usr/sbin/lsof', str(old)], capture_output=True, timeout=10)
    if readers.returncode != 1 or readers.stdout or readers.stderr:
        raise RuntimeError('Could not establish that the predecessor has no open descriptor')
    candidate = old.lstat()
    if (candidate.st_ino, candidate.st_blocks) != (expected_inode, expected_blocks):
        raise RuntimeError('Predecessor differs from the individually audited inode')
    if not stat.S_ISREG(candidate.st_mode) or candidate.st_uid != os.getuid() or candidate.st_nlink != 1:
        raise RuntimeError('Expected single-link regular repository cache file owned by the current user')
    if candidate.st_dev != home.stat().st_dev or time.time() - candidate.st_mtime < 12 * 3600:
        raise RuntimeError('Predecessor is too recent or on another filesystem')
    return candidate


def main():
    if sys.platform != 'darwin' or sys.argv[1:] not in (['preview'], ['retire']):
        raise RuntimeError('Expected preview or retire on the audited macOS host')
    lock.mkdir()
    try:
        (lock / 'pid').write_text(str(os.getpid()))
        candidate = verify_overlay()
        before = os.statvfs(home)
        if sys.argv[1] == 'retire':
            directory = os.open(home, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
            try:
                current = os.stat(old.name, dir_fd=directory, follow_symlinks=False)
                if (current.st_dev, current.st_ino, current.st_nlink, current.st_mtime_ns, current.st_size) != (
                    candidate.st_dev, candidate.st_ino, candidate.st_nlink, candidate.st_mtime_ns, candidate.st_size
                ):
                    raise RuntimeError('Predecessor identity changed before removal')
                os.unlink(old.name, dir_fd=directory)
            finally:
                os.close(directory)
        after = os.statvfs(home)
        print(json.dumps({
            'mode': sys.argv[1], 'retired': not old.exists(), 'inode': candidate.st_ino,
            'allocatedBytes': candidate.st_blocks * 512,
            'hostFreeBeforeBytes': before.f_bavail * before.f_frsize,
            'hostFreeAfterBytes': after.f_bavail * after.f_frsize,
            'currentBacking': str(active), 'currentMount': str(mount),
        }))
    finally:
        (lock / 'pid').unlink(missing_ok=True)
        lock.rmdir()


if __name__ == '__main__':
    main()
