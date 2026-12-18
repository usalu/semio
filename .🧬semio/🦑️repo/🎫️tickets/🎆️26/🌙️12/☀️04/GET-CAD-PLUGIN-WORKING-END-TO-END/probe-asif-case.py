"""🧪 Verify case-sensitive APFS on an attached, disposable ASIF backing."""

import json
from pathlib import Path
import plistlib
import re
import signal
import subprocess
import sys

ROOT = Path(__file__).resolve().parent / "🗑️generated" / "asif-probe"
NAME = sys.argv[1] if len(sys.argv) > 1 else "unformatted.asif"
GEOMETRIES = {"unformatted.asif": (512_000_000, 246210286), "full.dmg": (103_079_215_104, 246221497)}
CAPACITY, ORIGINAL_INODE = GEOMETRIES[NAME]
IMAGE = ROOT / NAME
MOUNT = ROOT / "mount"
DISKUTIL = "/usr/sbin/diskutil"
HDIUTIL = "/usr/bin/hdiutil"
PEAK_ALLOCATED = 0


def sample_allocation(bounded):
    global PEAK_ALLOCATED
    PEAK_ALLOCATED = max(PEAK_ALLOCATED, IMAGE.lstat().st_blocks * 512)
    if bounded and PEAK_ALLOCATED > 512 * 1024 * 1024:
        raise RuntimeError("Disposable ASIF exceeded its 512 MiB physical probe bound")


def run(*args, bounded=True):
    sample_allocation(bounded)
    with subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
        for _ in range(300):
            try:
                stdout, stderr = child.communicate(timeout=0.1)
                break
            except subprocess.TimeoutExpired:
                try:
                    sample_allocation(bounded)
                except RuntimeError:
                    child.kill()
                    child.communicate()
                    raise
        else:
            child.kill()
            child.communicate()
            raise RuntimeError("Probe command did not finish in 30 seconds")
    sample_allocation(bounded)
    if child.returncode != 0:
        raise RuntimeError(stderr.decode(errors="replace")[-4096:])
    return stdout


def image_entities(required=True, bounded=True):
    rows = plistlib.loads(run(HDIUTIL, "info", "-plist", bounded=bounded))["images"]
    selected = [row for row in rows if row.get("image-path") == str(IMAGE)]
    if not selected and not required:
        return []
    if len(selected) != 1:
        raise RuntimeError("One exact disposable image association required")
    return selected[0]["system-entities"]


def detach(device):
    if device in {row.get("dev-entry") for row in image_entities(required=False, bounded=False)}:
        run(HDIUTIL, "detach", device, bounded=False)


def inspect_container():
    original = IMAGE.lstat()
    if original.st_ino != ORIGINAL_INODE or original.st_nlink != 1 or IMAGE.is_symlink() or image_entities(required=False):
        raise RuntimeError("Original detached disposable ASIF required")
    MOUNT.mkdir(exist_ok=True)
    run(DISKUTIL, "image", "attach", "--nobrowse", "--mountPoint", str(MOUNT), "--plist", str(IMAGE))
    entities = image_entities()
    whole = entities[0]["dev-entry"]
    try:
        volumes = [row for row in entities if row.get("mount-point") == str(MOUNT)]
        if len(volumes) != 1 or re.fullmatch(r"/dev/disk[0-9]+", whole) is None:
            raise RuntimeError("Exact disposable mount and original whole disk required")
        volume = volumes[0]["dev-entry"]
        info = plistlib.loads(run(DISKUTIL, "info", "-plist", volume))
        container = info.get("APFSContainerReference") or info["ParentWholeDisk"]
        if re.fullmatch(r"disk[0-9]+", container) is None:
            raise RuntimeError("Exact APFS synthesized whole disk required")
        rows = plistlib.loads(run(DISKUTIL, "apfs", "list", "-plist", container))["Containers"]
        selected = [row for row in rows if row.get("ContainerReference") == container]
        if len(selected) != 1:
            raise RuntimeError("One exact APFS container required")
        container_info = selected[0]
        print(json.dumps({"imageWhole": whole, "mountedVolume": volume, "container": container, "designatedPhysicalStore": container_info.get("DesignatedPhysicalStore"), "physicalStores": container_info.get("PhysicalStores"), "volumes": [{"DeviceIdentifier": row.get("DeviceIdentifier"), "MountPoint": row.get("MountPoint")} for row in container_info.get("Volumes", [])]}))
    finally:
        detach(whole)
    if image_entities(required=False):
        raise RuntimeError("Disposable image remained attached")


def main():
    before = IMAGE.lstat()
    if IMAGE.is_symlink() or before.st_ino != ORIGINAL_INODE or before.st_nlink != 1:
        raise RuntimeError("Original disposable ASIF inode required")
    with IMAGE.open("rb") as backing:
        if backing.read(4) != b"shdw":
            raise RuntimeError("Original ASIF header required")
    entities = image_entities(required=False)
    if not entities:
        run(DISKUTIL, "image", "attach", "--noMount", "--plist", str(IMAGE))
        entities = image_entities()
    if len(entities) != 1 or entities[0].get("mount-point"):
        raise RuntimeError("Unattached filesystem on a single virtual image device required")
    device = entities[0].get("dev-entry", "")
    if re.fullmatch(r"/dev/disk[0-9]+", device) is None:
        raise RuntimeError("Whole disk image device required")
    try:
        fact = plistlib.loads(run(DISKUTIL, "info", "-plist", device))
        expected = {"DeviceNode": device, "BusProtocol": "Disk Image", "VirtualOrPhysical": "Virtual", "WholeDisk": True, "Internal": False, "MountPoint": "", "Content": "", "TotalSize": CAPACITY}
        if any(fact.get(key) != value for key, value in expected.items()):
            raise RuntimeError("Exact unformatted disposable disk facts required")
        run(DISKUTIL, "eraseDisk", "APFSX", "semio-cad-probe", "GPT", device)
        formatted_entities = [{key: value for key, value in row.items() if key in {"dev-entry", "mount-point", "content-hint"}} for row in image_entities()]
    finally:
        detach(device)
    MOUNT.mkdir(exist_ok=True)
    attached = plistlib.loads(run(DISKUTIL, "image", "attach", "--nobrowse", "--mountPoint", str(MOUNT), "--plist", str(IMAGE)))
    whole = [row["dev-entry"] for row in attached["system-entities"] if re.fullmatch(r"(?:/dev/)?disk[0-9]+", row.get("dev-entry", ""))]
    current = image_entities()
    associated = {row.get("dev-entry") for row in current}
    candidates = [item if item.startswith("/dev/") else "/dev/" + item for item in whole]
    device = next(item for item in current if item.get("dev-entry") in candidates)["dev-entry"]
    try:
        if device not in associated or not any(row.get("mount-point") == str(MOUNT) for row in current):
            raise RuntimeError("Original ASIF and exact scratch mount required")
        with (MOUNT / "case-proof").open("xb") as lower:
            lower.write(b"lower")
        with (MOUNT / "CASE-PROOF").open("xb") as upper:
            upper.write(b"upper")
        lower, upper = MOUNT / "case-proof", MOUNT / "CASE-PROOF"
        if lower.stat().st_ino == upper.stat().st_ino or lower.read_bytes() != b"lower" or upper.read_bytes() != b"upper":
            raise RuntimeError("Independent case-sensitive files required")
    finally:
        detach(device)
    after = IMAGE.lstat()
    if (after.st_dev, after.st_ino, after.st_nlink) != (before.st_dev, before.st_ino, before.st_nlink):
        raise RuntimeError("Original sparse backing required after formatting")
    print(json.dumps({"caseSensitive": True, "logicalBytes": CAPACITY, "allocatedBytes": after.st_blocks * 512, "peakAllocatedBytes": PEAK_ALLOCATED, "formattedEntities": formatted_entities, "detached": not image_entities(required=False)}))


def cancel(signum, _frame):
    raise SystemExit(128 + signum)


for handled in (signal.SIGINT, signal.SIGTERM):
    signal.signal(handled, cancel)

if len(sys.argv) > 2 and sys.argv[2] == "inspect":
    inspect_container()
else:
    main()
