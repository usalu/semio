#!/usr/bin/env python3
"""🧹 Remove the obsolete, private bootstrap scratch after checking its boundary."""

import os
import shutil
import stat
import sys
import time
from pathlib import Path


root = Path(sys.argv[1]).resolve(strict=True)
scratch = root / "ls"
assert root.name == "🗑️generated"
assert root.parent.name == "SEMIO-MCP-WORKING-END-TO-END"
assert scratch.is_dir() and not scratch.is_symlink()
assert not (scratch / "b/r").exists()
assert time.time() - scratch.stat().st_mtime > 3 * 3600
uid = os.getuid()
device = scratch.stat().st_dev

for path, dirs, _ in os.walk(scratch, topdown=True, followlinks=False):
    directory = Path(path)
    identity = directory.lstat()
    assert stat.S_ISDIR(identity.st_mode) and identity.st_uid == uid and identity.st_dev == device, directory
    mode = stat.S_IMODE(identity.st_mode)
    if mode & stat.S_IRWXU != stat.S_IRWXU:
        directory.chmod(mode | stat.S_IRWXU, follow_symlinks=False)
    dirs[:] = [name for name in dirs if not (directory / name).is_symlink()]

shutil.rmtree(scratch)
