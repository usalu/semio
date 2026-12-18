"""🔬 Inspect only the declared repository Rust image and its current kernel association."""

import json
from pathlib import Path
import plistlib
import subprocess

workspace = Path.cwd()
path = workspace / ".cache" / "b" / "r" / "fixed.dmg"
mount = path.parent / "m"
before = path.lstat()
all_rows = plistlib.loads(subprocess.run(["/usr/bin/hdiutil", "info", "-plist"], capture_output=True, check=True, timeout=15).stdout)["images"]
matching = [row for row in all_rows if row["image-path"] == str(path)]
after = path.lstat()
if (before.st_dev, before.st_ino, before.st_size) != (after.st_dev, after.st_ino, after.st_size):
    raise RuntimeError("Rust backing changed during observation")
print(json.dumps({"matches": [row.get("system-entities") for row in matching], "inode": before.st_ino, "bytes": before.st_size, "hostBytes": before.st_blocks * 512, "underlying": mount.lstat().st_dev == before.st_dev, "mountEntries": sum(1 for _ in mount.iterdir())}))
