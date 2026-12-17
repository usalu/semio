import argparse
import hashlib
import os
from pathlib import Path
import plistlib
import re
import signal
import subprocess

home = Path.home()
mount = home / ".lv"
image = home / ".lv.sparseimage"
lock = home / ".lv.lock"
expected_uuid = "68951808-F677-441F-A9DC-3BA78BA98691"
markers = [".semio-overlay-volume", ".fseventsd/no_log", ".metadata_never_index"]
diskutil = "/usr/sbin/diskutil"
hdiutil = "/usr/bin/hdiutil"

def plist(command):
    return plistlib.loads(subprocess.check_output(command))

def image_device():
    images = plist([hdiutil, "info", "-plist"])["images"]
    matches = [item for item in images if item.get("image-path") == str(image)]
    if not matches:
        return None
    if len(matches) != 1:
        raise RuntimeError("expected one attached checkout image")
    entities = matches[0]["system-entities"]
    if str(mount) not in [item.get("mount-point") for item in entities]:
        raise RuntimeError("checkout image has an unexpected mount point")
    disks = [item["dev-entry"] for item in entities if re.fullmatch(r"/dev/disk\d+", item.get("dev-entry", ""))]
    if not disks:
        raise RuntimeError("checkout image has no whole device")
    return disks[0]

def snapshot():
    info = plist([diskutil, "info", "-plist", str(mount)])
    if info.get("VolumeUUID") != expected_uuid or str(mount) != info.get("MountPoint"):
        raise RuntimeError("unexpected checkout volume identity")
    return {name: hashlib.sha256((mount / name).read_bytes()).hexdigest() for name in markers}

def active_holders():
    holders = []
    for path in (mount / "o").glob("*/c/.holders/*/*"):
        match = re.fullmatch(r"([1-9][0-9]*)(?:-[0-9a-f]{32})?", path.name)
        if match is None:
            raise RuntimeError(f"unrecognized checkout holder {path}")
        try:
            os.kill(int(match[1]), 0)
        except ProcessLookupError:
            continue
        except PermissionError:
            pass
        holders.append(match[1])
    result = subprocess.run(["/usr/sbin/lsof", "-nP", "-t", "+f", "--", str(mount)], capture_output=True, text=True)
    if result.returncode not in (0, 1) or result.stderr.strip():
        raise RuntimeError(f"failed to observe open checkout files: {result.stderr.strip()}")
    return sorted(set(holders + result.stdout.split()))

def report(label):
    capacity = os.statvfs(home)
    print(f"{label} allocated={image.stat().st_blocks * 512} host_free={capacity.f_bavail * capacity.f_frsize}", flush=True)

def cancel(number, frame):
    raise KeyboardInterrupt

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--apply", action="store_true")
    options = parser.parse_args()
    device = image_device()
    if device is None:
        raise RuntimeError("checkout image must initially be mounted")
    before = snapshot()
    print(f"device={device} holders={' '.join(active_holders())}", flush=True)
    report("before")
    if not options.apply:
        return
    lock.mkdir()
    inode = lock.stat().st_ino
    try:
        (lock / "pid").write_text(str(os.getpid()))
        holders = active_holders()
        if holders:
            raise RuntimeError(f"checkout users still active: {' '.join(holders)}")
        if image_device() != device or snapshot() != before:
            raise RuntimeError("checkout image changed before maintenance")
        try:
            subprocess.run([hdiutil, "detach", device], check=True)
            print("detached checkout volume", flush=True)
            subprocess.run([hdiutil, "compact", str(image), "-batteryallowed", "-puppetstrings"], check=True)
        finally:
            signal.signal(signal.SIGTERM, signal.SIG_IGN)
            signal.signal(signal.SIGINT, signal.SIG_IGN)
            if image_device() is None:
                mount.mkdir(exist_ok=True)
                subprocess.run([hdiutil, "attach", str(image), "-nobrowse", "-mountpoint", str(mount)], check=True)
            if snapshot() != before:
                raise RuntimeError("checkout markers changed across maintenance")
            report("restored")
    finally:
        if lock.stat().st_ino == inode and (lock / "pid").read_text() == str(os.getpid()):
            (lock / "pid").unlink()
            lock.rmdir()

if __name__ == "__main__":
    signal.signal(signal.SIGTERM, cancel)
    main()
