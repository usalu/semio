"""🧹️ Removes test build units that no build used in the last hours: sh native-cargo.sh --hold python3 prune-night.py <hours> [--apply] [--models]
Only .cache/native-mcp/b/night, or with --models the plugin units in models/b; both are rebuilt at any time; hold the build turn, so that no running build loses a unit. A unit counts as used when its lock file or any other file changed."""
import os, shutil, sys, time
R = os.path.realpath(os.path.dirname(os.path.abspath(__file__)) + '/../../../../../../../.cache/native-mcp/' + ('models/b' if '--models' in sys.argv else 'b/night')); hours = float(sys.argv[1]); now = time.time(); ages = {}; gone = 0
assert R.endswith(('/.cache/native-mcp/b/night', '/.cache/native-mcp/models/b'))
for base, dirs, _ in os.walk(R):
    if os.path.basename(base) != 'build': continue
    dirs[:] = []
    for crate in os.listdir(base):
        for unit in os.listdir(f'{base}/{crate}'):
            path = f'{base}/{crate}/{unit}'; size = 0; last = os.lstat(path).st_mtime
            for d, _, files in os.walk(path):
                for f in files:
                    s = os.lstat(f'{d}/{f}'); size += s.st_blocks * 512; last = max(last, s.st_mtime)
            age = (now - last) / 3600; key = min(int(age), 24); ages[key] = ages.get(key, 0) + size
            if age > hours:
                gone += size
                if '--apply' in sys.argv: shutil.rmtree(path)
print('GiB by hours since last use:', {k: round(v / 2**30, 2) for k, v in sorted(ages.items())})
print(f"{'removed' if '--apply' in sys.argv else 'would remove'} {gone / 2**30:.1f} GiB unused for {hours} h")
