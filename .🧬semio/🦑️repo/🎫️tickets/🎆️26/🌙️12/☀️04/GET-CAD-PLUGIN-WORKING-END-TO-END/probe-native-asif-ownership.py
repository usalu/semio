"""🔑 Test persisted ownership on the already measured disposable case-sensitive ASIF."""

from pathlib import Path
import json
import os
import plistlib
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent / "🗑️generated" / "asif-probe"
IMAGE = ROOT / "full.dmg"
MOUNT = ROOT / "mount"
HDIUTIL = "/usr/bin/hdiutil"
DISKUTIL = "/usr/sbin/diskutil"


def run(*args, expected=True):
    done = subprocess.run(args, capture_output=True, timeout=30)
    if expected and done.returncode:
        raise RuntimeError(done.stderr.decode(errors="replace")[:2000])
    return done


def roster():
    rows = plistlib.loads(run(HDIUTIL, "info", "-plist").stdout)["images"]
    return [row["system-entities"] for row in rows if row["image-path"] == str(IMAGE)]


def phase(owners):
    if roster() or IMAGE.is_symlink() or IMAGE.lstat().st_ino != 246221497 or MOUNT.is_symlink() or MOUNT.stat().st_dev != ROOT.stat().st_dev or list(MOUNT.iterdir()):
        raise RuntimeError("Exact inactive disposable image and empty mount required")
    options = ["--mountOptions", "owners"] if owners else []
    try:
        run(DISKUTIL, "image", "attach", "--nobrowse", *options, "--mountPoint", str(MOUNT), "--plist", str(IMAGE))
        facts = MOUNT.stat()
        print(json.dumps({"owners": owners, "uid": facts.st_uid, "gid": facts.st_gid, "mode": oct(facts.st_mode & 511), "caller": os.getuid()}), flush=True)
        if owners:
            try:
                (MOUNT / "ownership-probe-result").write_text("owned")
                print(json.dumps({"writeWithOwners": True}), flush=True)
            except PermissionError as error:
                print(json.dumps({"writeWithOwners": False, "error": str(error)}), flush=True)
        else:
            try:
                os.chown(MOUNT, os.getuid(), os.getgid())
                print(json.dumps({"chownWithoutOwners": True}), flush=True)
            except PermissionError as error:
                print(json.dumps({"chownWithoutOwners": False, "error": str(error)}), flush=True)
    finally:
        rows = roster()
        if rows:
            row, = rows
            device = row[0]["dev-entry"]
            if not re.fullmatch(r"/dev/disk[0-9]+", device) or [item["mount-point"] for item in row if "mount-point" in item] != [str(MOUNT)]:
                raise RuntimeError("Original disposable mount association changed")
            run(HDIUTIL, "detach", device)


phase(True)
phase(False)
phase(True)
