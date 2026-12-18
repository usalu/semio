"""🌱 Measure a small seeded APFSX image converted and grown as ASIF."""

from pathlib import Path
import json
import os
import plistlib
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent / "🗑️generated"
WORK = Path(tempfile.mkdtemp(dir=ROOT, prefix="asif-seed-"))
SEED = WORK / "seed"
INITIAL = WORK / "seed.dmg"
IMAGE = WORK / "full.dmg"
MOUNT = WORK / "m"
HDIUTIL = "/usr/bin/hdiutil"
DISKUTIL = "/usr/sbin/diskutil"
SIZE = 103_079_215_104
LIMIT = 384 * 1024 * 1024
PEAK = 0


def sample():
    global PEAK
    sizes = [item.stat().st_blocks * 512 for item in (INITIAL, IMAGE) if item.exists()]
    PEAK = max(PEAK, sum(sizes))
    if PEAK > LIMIT:
        raise RuntimeError("Seeded path exceeded its bounded physical allocation")


def run(*args):
    with subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        for _ in range(400):
            try:
                stdout, stderr = child.communicate(timeout=0.1)
                break
            except subprocess.TimeoutExpired:
                try:
                    sample()
                except RuntimeError:
                    child.kill()
                    child.communicate()
                    raise
        else:
            child.kill()
            child.communicate()
            raise RuntimeError("Seeded comparison exceeded its bounded duration")
        sample()
        if child.returncode != 0:
            raise RuntimeError(stderr.decode(errors="replace")[:2000])
        return stdout


def rows():
    return [row["system-entities"] for row in plistlib.loads(run(HDIUTIL, "info", "-plist"))["images"] if row["image-path"] == str(IMAGE)]


SEED.mkdir()
MOUNT.mkdir()
(SEED / "marker").write_text("seed")
run(HDIUTIL, "create", "-size", "64m", "-format", "UDRW", "-nospotlight", "-fs", "Case-sensitive APFS", "-volname", "semio", "-srcfolder", str(SEED), str(INITIAL))
run(DISKUTIL, "image", "create", "from", "--format", "ASIF", str(INITIAL), str(IMAGE))
with IMAGE.open("rb") as backing:
    if backing.read(4) != b"shdw":
        raise RuntimeError("Expected ASIF magic after seeded conversion")
run(DISKUTIL, "image", "resize", "--size", str(SIZE), str(IMAGE))
try:
    run(DISKUTIL, "image", "attach", "--nobrowse", "--mountOptions", "owners", "--mountPoint", str(MOUNT), "--plist", str(IMAGE))
    if (MOUNT / "marker").read_text() != "seed":
        raise RuntimeError("Seed bytes were not preserved")
    (MOUNT / "written-with-owners").write_text("verified")
    (MOUNT / "WRITTEN-WITH-OWNERS").write_text("case")
    if (MOUNT / "written-with-owners").stat().st_ino == (MOUNT / "WRITTEN-WITH-OWNERS").stat().st_ino:
        raise RuntimeError("Case-sensitive mounted APFS required")
    print(json.dumps({"logicalBytes": SIZE, "rootUid": MOUNT.stat().st_uid, "callerUid": os.getuid(), "writeWithOwners": True, "peakAllocatedBytes": PEAK}), flush=True)
finally:
    matching = rows()
    if matching:
        row, = matching
        device = row[0]["dev-entry"]
        if not re.fullmatch(r"/dev/disk[0-9]+", device) or [item["mount-point"] for item in row if "mount-point" in item] != [str(MOUNT)]:
            raise RuntimeError("Exact disposable ASIF mount required")
        run(HDIUTIL, "detach", device)
