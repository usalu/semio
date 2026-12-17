import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import signal
import subprocess
import sys

shared = runpy.run_path(str(Path(__file__).with_name("compact-overlay.py")))
mount, image, lock, expected_uuid = (shared[name] for name in ("mount", "image", "lock", "expected_uuid"))
plist, image_device, snapshot, active_holders, report = (
    shared[name] for name in ("plist", "image_device", "snapshot", "active_holders", "report")
)
diskutil, hdiutil, cancel = (shared[name] for name in ("diskutil", "hdiutil", "cancel"))
cut = Path("o/3f08/c/2c410b0e7e21")
schema = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema")

def checked(*argv):
    print(*argv, flush=True)
    subprocess.run(argv, check=True)

def info(target):
    return plist([diskutil, "info", "-plist", str(target)])

def attachment():
    records = plist([hdiutil, "info", "-plist"])["images"]
    matches = [record for record in records if record.get("image-path") == str(image)]
    if not matches:
        return None
    if len(matches) != 1:
        raise RuntimeError("checkout image has multiple attachments")
    return matches[0]

def mount_at(target):
    checked(hdiutil, "attach", str(image), "-nobrowse", "-mountpoint", str(target))
    details = info(target)
    if details.get("VolumeUUID") != expected_uuid:
        raise RuntimeError("checkout volume identity changed")
    return details

def whole(details):
    store = details["APFSPhysicalStores"][0]["APFSPhysicalStore"]
    return info(store)["ParentWholeDisk"]

def detach_attachment():
    record = attachment()
    if record is None:
        return
    devices = [item["dev-entry"] for item in record["system-entities"] if item.get("content-hint") == "GUID_partition_scheme"]
    if len(devices) != 1:
        raise RuntimeError("checkout image whole device is ambiguous")
    checked(hdiutil, "detach", devices[0])

def cut_receipt(root):
    import hashlib
    return tuple(hashlib.sha256((root / cut / schema / name).read_bytes()).hexdigest() for name in ("🦀️.rs", "🧭walk.rs"))

def additional_cut_receipt(root, digest):
    if digest is None:
        return None
    if not re.fullmatch(r"[a-f0-9]{64}", digest):
        raise RuntimeError("retained source must have a complete digest")
    source = root / "o/3f08/c" / digest[:12]
    marker = source / ".snapshot.json"
    if json.loads(marker.read_bytes())["digest"] != digest:
        raise RuntimeError("retained source digest changed")
    files = (marker, source / schema / "🦀️.rs", source / schema / "🧭walk.rs")
    return tuple(hashlib.sha256(file.read_bytes()).hexdigest() for file in files)

def offline_size(bytes_needed):
    checked(hdiutil, "resize", "-imageonly", "-sectors", str(bytes_needed // 512), str(image))

def clone_backup(target):
    clonefile = ctypes.CDLL(None, use_errno=True).clonefile
    clonefile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]
    clonefile.restype = ctypes.c_int
    if clonefile(os.fsencode(image), os.fsencode(target), 0):
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), str(target))
    if target.stat().st_size != image.stat().st_size:
        raise RuntimeError("checkout rollback clone length differs")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("work", type=Path)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--cap-gib", type=int, default=22)
    parser.add_argument("--retain-source")
    args = parser.parse_args()
    work = args.work.resolve()
    target = work / "m"
    backup = work / "rollback.sparseimage"
    initial = info(mount)
    size = info(whole(initial))["TotalSize"]
    physical = image.stat().st_blocks * 512
    device = image_device()
    before = snapshot()
    receipt = cut_receipt(mount)
    retained_receipt = additional_cut_receipt(mount, args.retain_source)
    cap = args.cap_gib * 1024**3
    target_container = cap - 512 * 1024**2
    limits = plist([diskutil, "apfs", "resizeContainer", initial["APFSContainerReference"], "limits", "-plist"])
    if not limits["MinimumSizeNoGuard"] <= target_container < initial["APFSContainerSize"]:
        raise RuntimeError("requested compact size is outside checkout volume limits")
    if receipt != ("982dd2dce3cc8b030436d8bd7b6a84d9d1137876b0a9879386e7b4762200304c", "695b0317b339acf9c7483cea6719690553c7482449f90b87582fc8b27fcb7f8b"):
        raise RuntimeError("retained BIM source differs before maintenance")
    if work.parent.stat().st_dev != image.stat().st_dev:
        raise RuntimeError("rollback must use the same host filesystem")
    print(f"device={device} image_size={size} holders={' '.join(active_holders())}", flush=True)
    print(f"compact_target={target_container} apfs_minimum={limits['MinimumSizeNoGuard']} retained_source={args.retain_source}", flush=True)
    report("before")
    if not args.apply:
        return
    work.mkdir()
    target.mkdir()
    lock.mkdir()
    pid_file = lock / "pid"
    inode = lock.stat().st_ino
    committed = False
    cloned = False
    try:
        pid_file.write_text(str(os.getpid()))
        holders = active_holders()
        if holders or device != image_device() or snapshot() != before:
            raise RuntimeError(f"checkout users or mount changed: {holders}")
        try:
            checked(hdiutil, "detach", device)
            clone_backup(backup)
            cloned = True
            details = mount_at(target)
            checked(diskutil, "apfs", "resizeContainer", details["APFSContainerReference"], str(target_container))
            detach_attachment()
            offline_size(cap)
            checked(hdiutil, "compact", str(image), "-batteryallowed", "-puppetstrings")
            offline_size(size)
            details = mount_at(target)
            checked(diskutil, "apfs", "resizeContainer", details["APFSContainerReference"], "0")
            detach_attachment()
            mount_at(target)
            checked(diskutil, "verifyVolume", str(target))
            detach_attachment()
            restored = mount_at(mount)
            if info(whole(restored))["TotalSize"] != size:
                raise RuntimeError("checkout image capacity changed across maintenance")
            container_delta = restored["APFSContainerSize"] - initial["APFSContainerSize"]
            if abs(container_delta) > 1024**2:
                raise RuntimeError(f"checkout APFS capacity changed by {container_delta} bytes")
            if snapshot() != before or cut_receipt(mount) != receipt or additional_cut_receipt(mount, args.retain_source) != retained_receipt:
                raise RuntimeError("checkout markers or source changed across maintenance")
            if image.stat().st_blocks * 512 >= physical:
                raise RuntimeError("checkout image did not release physical allocation")
            committed = True
        finally:
            signal.signal(signal.SIGTERM, signal.SIG_IGN)
            signal.signal(signal.SIGINT, signal.SIG_IGN)
            if not committed:
                if cloned:
                    detach_attachment()
                    os.replace(backup, image)
                if attachment() is None:
                    mount_at(mount)
                if snapshot() != before or cut_receipt(mount) != receipt or additional_cut_receipt(mount, args.retain_source) != retained_receipt:
                    raise RuntimeError("checkout rollback failed integrity checks")
            else:
                backup.unlink()
            report("restored")
    finally:
        if lock.exists() and lock.stat().st_ino == inode:
            if not pid_file.exists() or pid_file.read_text() == str(os.getpid()):
                pid_file.unlink(missing_ok=True)
                lock.rmdir()

if __name__ == "__main__":
    signal.signal(signal.SIGTERM, cancel)
    main()
