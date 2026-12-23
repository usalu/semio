"""🧹️ Deletes compiled units of the ticket's test build that two newer builds of the same crate have replaced. Usage: python3 -I <this file> <target dir> <minutes untouched>"""
import pathlib
import shutil
import sys
import time

root = pathlib.Path(sys.argv[1]) / "debug" / "build"
age = float(sys.argv[2]) * 60
freed = count = 0
for crate in root.iterdir():
    if not crate.is_dir():
        continue
    units = sorted((unit for unit in crate.iterdir() if unit.is_dir()), key=lambda unit: unit.stat().st_mtime, reverse=True)
    for unit in units[2:]:
        if time.time() - unit.stat().st_mtime > age:
            freed += sum(file.stat().st_blocks * 512 for file in unit.rglob("*") if file.is_file())
            count += 1
            shutil.rmtree(unit, ignore_errors=True)
print(count, "units", freed >> 20, "MB")
