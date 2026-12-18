"""🧷 Retire the two independently observed stranded kernel attachments without changing their backing files."""

from hashlib import sha256
import json
from pathlib import Path
import plistlib
import re
import sqlite3
import subprocess

ROOT = Path.cwd()
CURRENT = ROOT / ".cache" / "b" / "r"
RETAINED = CURRENT.with_name("birth-dfa2a0a27e7247b7c60319aa")
LEASES = ROOT / ".cache" / "b" / "l" / "m" / "data"
HDIUTIL = "/usr/bin/hdiutil"
DISKUTIL = "/usr/sbin/diskutil"
RECEIPT_SHA256 = "70b6a4166ab31c3fed377b3b1275cf39f84a3707b8d62b2ffca120859cd72351"
EXPECTED_NEW_BYTES = 103_079_215_104


def plist(*args):
    return plistlib.loads(subprocess.run(args, timeout=20, capture_output=True, check=True).stdout)


def assert_backings():
    fresh = CURRENT / "fixed.dmg"
    old = RETAINED / "fixed.dmg"
    receipt = RETAINED / "image.json"
    old_stat = old.lstat()
    fresh_stat = fresh.lstat()
    if old.is_symlink() or fresh.is_symlink() or not old.is_file() or not fresh.is_file() or old_stat.st_nlink != 1 or fresh_stat.st_nlink != 1:
        raise RuntimeError("Exact single-link image backings required")
    if old_stat.st_ino != 237890769 or fresh_stat.st_ino != 246653960 or fresh_stat.st_size != 4194304:
        raise RuntimeError("Observed backing inode or extent changed")
    if (CURRENT / "image.json").exists() or sha256(receipt.read_bytes()).hexdigest() != RECEIPT_SHA256:
        raise RuntimeError("Published receipt evidence changed")
    with fresh.open("rb") as image:
        if image.read(4) != b"shdw":
            raise RuntimeError("Observed ASIF header changed")
    mount = CURRENT / "m"
    if mount.is_symlink() or mount.lstat().st_dev != fresh_stat.st_dev or next(mount.iterdir(), None) is not None:
        raise RuntimeError("Exact inactive underlying Rust mount required")


def observe():
    assert_backings()
    inventory = plist(HDIUTIL, "info", "-plist")["images"]
    original = str(CURRENT / "fixed.dmg")
    old_mount = str(RETAINED / "m")
    matches = [row for row in inventory if row["image-path"] == original]
    actions = {}
    for row in matches:
        entities = row["system-entities"]
        whole = [entity["dev-entry"] for entity in entities if re.fullmatch(r"/dev/disk[0-9]+", entity["dev-entry"])]
        mounts = [entity["mount-point"] for entity in entities if "mount-point" in entity]
        first = entities[0]
        if len(entities) == 1 and not mounts and whole and first.get("content-hint") == "":
            if "blank" in actions:
                raise RuntimeError("Ambiguous blank ASIF")
            device, = whole
            facts = plist(DISKUTIL, "info", "-plist", device)
            if facts.get("DeviceNode") != device or not facts.get("WholeDisk") or facts.get("Content") != "" or facts.get("MountPoint") != "" or facts.get("TotalSize") != EXPECTED_NEW_BYTES:
                raise RuntimeError("Exact unformatted whole device required")
            actions["blank"] = device
        elif mounts == [old_mount] and whole and whole[0] == first["dev-entry"] and first.get("content-hint") == "GUID_partition_scheme":
            if "retained" in actions:
                raise RuntimeError("Ambiguous preserved Rust mount")
            device = whole[0]
            volume, = [e["dev-entry"] for e in entities if e.get("mount-point") == old_mount]
            mounted = plist(DISKUTIL, "info", "-plist", volume)
            if mounted.get("MountPoint") != old_mount or (RETAINED / "m").lstat().st_dev == RETAINED.lstat().st_dev:
                raise RuntimeError("Exact retained generation mount required")
            actions["retained"] = device
        else:
            raise RuntimeError("Unknown Rust kernel attachment retained")
    return actions


name = "native-fixed-image:" + str(CURRENT)
lock = LEASES / (sha256(name.encode()).hexdigest() + ".sqlite")
lock_stat = lock.lstat()
if lock.is_symlink() or not lock.is_file() or lock_stat.st_nlink != 1:
    raise RuntimeError("Exact existing native resource lock required")
db = sqlite3.connect(lock.as_uri() + "?mode=rw", uri=True, timeout=0)
try:
    if db.execute("PRAGMA journal_mode").fetchone() != ("delete",):
        raise RuntimeError("Rollback journal physical lease required")
    db.execute("BEGIN EXCLUSIVE")
    if db.execute("PRAGMA application_id").fetchone() != (1397574739,) or db.execute("SELECT id, version, resource FROM semio_resource_lease").fetchall() != [(1, 1, name)]:
        raise RuntimeError("Rust resource lease identity changed")
    for role in ["retained", "blank"]:
        first = observe()
        if role not in first:
            continue
        if first != observe() or (lock.lstat().st_dev, lock.lstat().st_ino) != (lock_stat.st_dev, lock_stat.st_ino):
            raise RuntimeError("Native inventory or resource identity changed")
        subprocess.run([HDIUTIL, "detach", first[role]], check=True, timeout=25)
        print(json.dumps({"detached": role, "device": first[role]}), flush=True)
    if observe():
        raise RuntimeError("Rust attachment remains")
finally:
    db.rollback()
    db.close()
