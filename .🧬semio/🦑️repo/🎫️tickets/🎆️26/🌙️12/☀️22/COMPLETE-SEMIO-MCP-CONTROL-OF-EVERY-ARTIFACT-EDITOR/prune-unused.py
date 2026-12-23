"""🧺️ Removes units of our own debug build folder that no build wrote or read for the given hours; runs only as a turn of the build queue, never beside a build. python3 prune-unused.py [hours] [--dry-run]"""
import os, shutil, sys, time
base = '/Users/ueli/Documents/semio/.cache/native-mcp/b/debug/build'
hours = float(next((a for a in sys.argv[1:] if not a.startswith('--')), 6)); limit = time.time() - hours * 3600
freed = count = 0
for package in os.listdir(base):
    for unit in os.listdir(f'{base}/{package}'):
        folder = f'{base}/{package}/{unit}'; size = last = 0
        for root, _, files in os.walk(folder):
            for name in files:
                try: s = os.lstat(f'{root}/{name}')
                except OSError: continue
                size += s.st_blocks * 512; last = max(last, s.st_mtime, s.st_atime)
        if last < limit:
            freed += size; count += 1
            if '--dry-run' not in sys.argv: shutil.rmtree(folder, ignore_errors=True)
print(f'{count} units unused for {hours:g} h, {freed / 1e9:.1f} GB')
