import datetime
import hashlib
import json
import re
import shutil
import stat
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
root = Path.home() / ".l/3f08/x/p-16c1dec9/m"
source = root / "cargo/release/captures"
mirror = root / "b/r/semio-cargo-provenance"
archive = ticket / "🗑️generated/cache-recovery/release-compiler-reports"
cutoff = datetime.datetime(2026, 12, 24, tzinfo=datetime.timezone.utc).timestamp()

def identity(path):
    s = path.lstat()
    assert stat.S_ISREG(s.st_mode) and s.st_nlink == 1
    assert 0 < s.st_size < 10 * 1024**2 and s.st_mtime < cutoff
    return (s.st_dev, s.st_ino, s.st_size, s.st_ctime_ns, s.st_mtime_ns)

def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def unused(directory):
    result = subprocess.run(["/usr/sbin/lsof", "-Fn", "+d", str(directory)], capture_output=True)
    assert result.returncode == 1 and not result.stdout and not result.stderr, result

matched = []
for current in sorted(source.iterdir()):
    if not re.fullmatch(r"cargo-unit-provenance-cargo-(?:artifacts|relay)-[A-Za-z0-9-]+[.]json", current.name):
        continue
    copy = mirror / current.name
    if current.lstat().st_mtime >= cutoff or not copy.is_file():
        continue
    first, second = identity(current), identity(copy)
    assert first[0] == second[0] and first[2] == second[2]
    raw = json.loads(current.read_bytes())
    assert isinstance(raw["schema"], str) and isinstance(raw["manifest"], str)
    assert isinstance(raw["units"], list) and isinstance(raw["builtAtMs"], int)
    assert raw["builtAtMs"] < cutoff * 1000 and isinstance(raw["status"], int), current
    matched.append((current, copy, first, second, digest(current)))
assert len(matched) == 22 and 76_000_000 < sum(row[2][2] for row in matched) < 79_000_000
archive.parent.mkdir(parents=True, exist_ok=True)
assert source.stat().st_dev != archive.parent.stat().st_dev
stage = archive.with_name(archive.name + ".stage")
stage.mkdir()
for current, copy, first, second, checksum in matched:
    destination = stage / current.name
    shutil.copy2(current, destination)
    assert digest(destination) == digest(copy) == checksum
    assert identity(current) == first and identity(copy) == second
stage.rename(archive)
unused(source)
unused(mirror)
before = shutil.disk_usage(root).free
for current, copy, first, second, checksum in matched:
    assert identity(current) == first and identity(copy) == second
    assert digest(archive / current.name) == checksum
for current, copy, first, second, checksum in matched:
    for item, observed in ((current, first), (copy, second)):
        assert identity(item) == observed
        detached = item.with_name(".block-release-retire-" + item.name)
        assert not detached.exists(), detached
        item.rename(detached)
        detached.unlink()
print(f"{len(matched)} verified closed release reports archived and both duplicate names retired; compiler bytes free {before} → {shutil.disk_usage(root).free}")
