"""🔍 Observe the exact native attach and disk facts for an unpublished disposable ASIF."""

import json
from pathlib import Path
import plistlib
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent / "🗑️generated"
DISKUTIL = "/usr/sbin/diskutil"
HDIUTIL = "/usr/bin/hdiutil"
SIZE = 103_079_215_104


def read_plist(command):
    return plistlib.loads(subprocess.run(command, check=True, capture_output=True, timeout=30).stdout)


with tempfile.TemporaryDirectory(dir=ROOT, prefix="asif-nomount-") as work:
    image = str(Path(work) / "probe.dmg")
    read_plist([DISKUTIL, "image", "create", "blank", "--format", "ASIF", "--size", str(SIZE), "--fs", "none", "--plist", image])
    try:
        attached = read_plist([DISKUTIL, "image", "attach", "--noMount", "--plist", image])
        print(json.dumps({"attach": attached}, default=str), flush=True)
    finally:
        rows = [row for row in read_plist([HDIUTIL, "info", "-plist"])["images"] if row.get("image-path") == image]
        if len(rows) == 1:
            entities = rows[0]["system-entities"]
            if len(entities) != 1 or entities[0].get("mount-point") or not re.fullmatch(r"/dev/disk[0-9]+", entities[0]["dev-entry"]):
                raise RuntimeError("Unknown disposable ASIF association")
            device = entities[0]["dev-entry"]
            try:
                facts = read_plist([DISKUTIL, "info", "-plist", device])
                print(json.dumps({"inventory": entities, "disk": {key: facts.get(key) for key in ["DeviceIdentifier", "ParentWholeDisk", "BusProtocol", "VirtualOrPhysical", "WholeDisk", "Internal", "MountPoint", "Content", "TotalSize"]}}, default=str), flush=True)
            finally:
                subprocess.run([HDIUTIL, "detach", device], check=True, timeout=30)
