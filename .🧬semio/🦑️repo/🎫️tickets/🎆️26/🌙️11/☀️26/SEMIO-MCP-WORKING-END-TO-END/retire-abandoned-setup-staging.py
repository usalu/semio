import os
import re
import shutil
import stat
import subprocess
import sys
import time
from pathlib import Path


root = Path.cwd() / '.cache/f/setup-tmp'
assert root == root.resolve() and root.is_dir()
assert root.stat().st_dev == root.parent.stat().st_dev
assert not subprocess.check_output(['git', 'ls-files', '--', str(root)], text=True)
assert str(root) not in subprocess.check_output(['/sbin/mount'], text=True)
cutoff = time.time() - 3 * 24 * 60 * 60
selected = []
for child in sorted(root.iterdir()):
    if not re.fullmatch(r'[0-9a-f]{12}', child.name) or not stat.S_ISDIR(child.lstat().st_mode):
        continue
    if child.stat().st_mtime >= cutoff or child.stat().st_dev != root.stat().st_dev:
        continue
    if not {p.name for p in child.iterdir()} <= {'out'}:
        continue
    entries = [p for p in child.rglob('*')]
    if any(p.lstat().st_mtime >= cutoff or p.lstat().st_dev != root.stat().st_dev for p in entries):
        continue
    selected.append((child, child.stat().st_ino, sum(p.lstat().st_blocks * 512 for p in entries)))

census = subprocess.run(['/usr/sbin/lsof', '-nP', '-u', subprocess.check_output(['/usr/bin/id', '-un'], text=True).strip(), '-Fpfn'], capture_output=True, check=True, text=True, timeout=15)
assert all(f'{path}/' not in census.stdout and f'n{path}\n' not in census.stdout for path, _, _ in selected)
before = shutil.disk_usage(root).free
if '--apply' in sys.argv:
    for path, inode, _ in selected:
        assert path.stat().st_ino == inode and path.stat().st_mtime < cutoff
        shutil.rmtree(path)
print({'applied': '--apply' in sys.argv, 'directories': len(selected), 'allocatedBytes': sum(row[2] for row in selected), 'availableBefore': before, 'availableAfter': shutil.disk_usage(root).free})
