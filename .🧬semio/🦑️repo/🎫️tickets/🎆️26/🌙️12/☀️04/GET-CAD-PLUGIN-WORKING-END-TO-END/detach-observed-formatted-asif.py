"""🧷 Detach the observed unpublished APFS image under the existing exclusive resource lock."""

from hashlib import sha256
import json
from pathlib import Path
import plistlib
import re
import sqlite3
import subprocess

ROOT = Path.cwd()
CURRENT = ROOT / ".cache" / "b" / "r"
LEASES = ROOT / ".cache" / "b" / "l" / "m" / "data"
HDIUTIL = "/usr/bin/hdiutil"
DISKUTIL = "/usr/sbin/diskutil"
ORIGINAL_INODE = 247068120
VIRTUAL_BYTES = 103_079_215_104


def read(*command):
    return plistlib.loads(subprocess.run(command, timeout=20, check=True, capture_output=True).stdout)


def observe():
    image = CURRENT / "fixed.dmg"
    backing = image.lstat()
    mount = CURRENT / "m"
    if backing.st_ino != ORIGINAL_INODE or backing.st_nlink != 1 or image.is_symlink() or not image.is_file():
        raise RuntimeError("Observed formatted backing changed")
    if mount.is_symlink() or mount.lstat().st_dev != backing.st_dev or next(mount.iterdir(), None) is not None or (CURRENT / "image.json").exists():
        raise RuntimeError("Exact unpublished underlying mount required")
    with image.open("rb") as backing_file:
        if backing_file.read(4) != b"shdw":
            raise RuntimeError("Exact formatted ASIF signature required")
    inventory = read(HDIUTIL, "info", "-plist")["images"]
    matches = [row for row in inventory if row["image-path"] == str(image)]
    if not matches:
        return None
    row, = matches
    entities = row["system-entities"]
    if any(entry.get("mount-point") for entry in entities):
        raise RuntimeError("Mounted or foreign volume is retained")
    device = entities[0]["dev-entry"]
    if not re.fullmatch(r"/dev/disk[0-9]+", device) or entities[0].get("content-hint") != "GUID_partition_scheme":
        raise RuntimeError("Original virtual physical whole disk required")
    volume = [entry["dev-entry"] for entry in entities if entry.get("content-hint") == "41504653-0000-11AA-AA11-00306543ECAC"]
    volume, = volume
    match = re.fullmatch(r"/dev/(disk[0-9]+)s[0-9]+", volume)
    if not match:
        raise RuntimeError("Synthesized APFS volume required")
    container = match[1]
    property_list, = read(DISKUTIL, "apfs", "list", "-plist", container)["Containers"]
    store = property_list["DesignatedPhysicalStore"]
    actual_store, = [item["DeviceIdentifier"] for item in property_list["PhysicalStores"]]
    actual_volume, = [item["DeviceIdentifier"] for item in property_list["Volumes"]]
    devices = [entry["dev-entry"] for entry in entities]
    if property_list["ContainerReference"] != container or store != actual_store or "/dev/" + actual_volume != volume or not re.fullmatch(re.escape(device) + r"s[0-9]+", "/dev/" + store) or "/dev/" + store not in devices or "/dev/" + container not in devices:
        raise RuntimeError("Independent APFS physical store proof changed")
    if len(set(devices)) != len(devices) or any(candidate not in ["/dev/" + container, volume, device] and not re.fullmatch(re.escape(device) + r"s[0-9]+", candidate) for candidate in devices):
        raise RuntimeError("Unassociated APFS device")
    facts = read(DISKUTIL, "info", "-plist", device)
    if facts.get("DeviceNode") != device or not facts.get("WholeDisk") or facts.get("TotalSize") != VIRTUAL_BYTES or facts.get("VirtualOrPhysical") != "Virtual":
        raise RuntimeError("Original virtual geometry changed")
    return device, container, store, volume


resource = "native-fixed-image:" + str(CURRENT)
lock = LEASES / (sha256(resource.encode()).hexdigest() + ".sqlite")
original = lock.lstat()
if lock.is_symlink() or not lock.is_file() or original.st_nlink != 1:
    raise RuntimeError("Original resource database required")
db = sqlite3.connect(lock.as_uri() + "?mode=rw", uri=True, timeout=0)
try:
    if db.execute("PRAGMA journal_mode").fetchone() != ("delete",):
        raise RuntimeError("Rollback journal physical lease required")
    db.execute("BEGIN EXCLUSIVE")
    if db.execute("PRAGMA application_id").fetchone() != (1397574739,) or db.execute("SELECT id, version, resource FROM semio_resource_lease").fetchall() != [(1, 1, resource)]:
        raise RuntimeError("Rust resource lease identity changed")
    first = observe()
    if first is not None:
        if first != observe() or (lock.lstat().st_dev, lock.lstat().st_ino) != (original.st_dev, original.st_ino):
            raise RuntimeError("Original device association changed")
        subprocess.run([HDIUTIL, "detach", first[0]], check=True, timeout=25)
        print(json.dumps({"detached": first}), flush=True)
    if observe() is not None:
        raise RuntimeError("Device remained attached")
finally:
    db.rollback()
    db.close()
