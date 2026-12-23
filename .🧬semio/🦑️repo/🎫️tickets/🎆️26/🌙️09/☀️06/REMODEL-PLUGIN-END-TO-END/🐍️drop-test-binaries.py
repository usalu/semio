"""🧹 Deletes linked test programs (extensionless executables over 5 MB) older than the given minutes from a unit build folder; libraries stay. Run only under the build lock. Usage: python3 -I <this file> <build folder> <minutes>"""
import os
import pathlib
import sys
import time

freed = count = 0
limit = time.time() - float(sys.argv[2]) * 60
for file in (pathlib.Path(sys.argv[1]) / "debug" / "build").rglob("*"):
    if file.suffix or not file.is_file() or file.is_symlink():
        continue
    stat = file.stat()
    if stat.st_size > 5 << 20 and stat.st_mtime < limit and os.access(file, os.X_OK):
        freed += stat.st_blocks * 512
        count += 1
        file.unlink()
print(count, "test programs", freed >> 20, "MB")
