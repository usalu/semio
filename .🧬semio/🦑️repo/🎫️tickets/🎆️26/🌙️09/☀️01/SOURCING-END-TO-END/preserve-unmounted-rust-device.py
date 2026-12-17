import gzip
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import plistlib
import stat
import subprocess
import sys


BACKING = "/Users/ueli/Documents/semio/.cache/b/r/fixed.dmg"
DISK = "/dev/disk14"
RAW = "/dev/rdisk14"
VOLUME = "/dev/disk15s1"
UUID = "363DD4E5-D78F-43AE-B515-D313F8D2C4F9"
SIZE = 20_400_087_040
CHUNK = 4 * 1024 * 1024
MIN_FREE = 8 * 1024 ** 3


def original_device():
    roster = plistlib.loads(subprocess.check_output(("/usr/bin/hdiutil", "info", "-plist"), timeout=15))
    matches = [image for image in roster["images"] if image.get("image-path") == BACKING]
    if len(matches) != 1:
        raise RuntimeError("The original image association is no longer unique")
    entities = matches[0]["system-entities"]
    if {item.get("dev-entry") for item in entities} != {DISK, "/dev/disk14s1", "/dev/disk15", VOLUME} or any(item.get("mount-point") for item in entities):
        raise RuntimeError("The original disk mapping is no longer unmounted")
    disk = plistlib.loads(subprocess.check_output(("/usr/sbin/diskutil", "info", "-plist", DISK), timeout=15))
    volume = plistlib.loads(subprocess.check_output(("/usr/sbin/diskutil", "info", "-plist", VOLUME), timeout=15))
    if disk.get("TotalSize") != SIZE or volume.get("VolumeUUID") != UUID or volume.get("Mounted") or Path(BACKING).exists():
        raise RuntimeError("The original unmounted volume identity changed")


def read_image(source, target, total, check_space):
    remaining = total
    digest = hashlib.sha256()
    while remaining:
        if remaining == total or remaining % (64 * CHUNK) == total % (64 * CHUNK):
            check_space(total - remaining)
        block = source.read(min(CHUNK, remaining))
        if not block or len(block) % 512:
            raise RuntimeError("Incomplete original block-device read")
        digest.update(block)
        target.write(block)
        remaining -= len(block)
    if source.read(512):
        raise RuntimeError("Original block-device size changed")
    return digest.hexdigest()


def main():
    original_device()
    folder = Path(__file__).resolve().parent / "🗑️generated"
    staging = folder / "unmounted-rust-device-dec17.img.gz.part"
    published = folder / "unmounted-rust-device-dec17.img.gz"
    receipt = folder / "unmounted-rust-device-dec17.json"
    if published.exists() or receipt.exists():
        raise RuntimeError("Original recovery output already exists")

    def check_space(position):
        usage = os.statvfs(folder)
        if usage.f_bavail * usage.f_frsize < MIN_FREE:
            raise RuntimeError("Insufficient physical space to preserve original image")
        if position == 0 or position % (256 * CHUNK) == 0:
            print(f"Preserving original image bytes {position:,} of {SIZE:,}", flush=True)

    fd = os.open(RAW, os.O_RDONLY | os.O_NOFOLLOW)
    with os.fdopen(fd, "rb", buffering=0) as source:
        device = os.fstat(fd)
        if not stat.S_ISCHR(device.st_mode) or device.st_rdev != 16777256:
            raise RuntimeError("Original raw disk device required")
        with staging.open("xb") as target:
            with gzip.GzipFile(filename="", mode="wb", compresslevel=1, fileobj=target, mtime=0) as compressed:
                digest = read_image(source, compressed, SIZE, check_space)
            target.flush()
            os.fsync(target.fileno())
        original_device()
        if os.fstat(fd).st_rdev != device.st_rdev:
            raise RuntimeError("Original raw device changed during capture")
    os.link(staging, published)
    staging.unlink()
    data = {"size": SIZE, "sha256": digest, "volumeUuid": UUID, "archiveBytes": published.stat().st_size}
    with receipt.open("x", encoding="utf-8") as output:
        output.write(json.dumps(data) + "\n")
        output.flush()
        os.fsync(output.fileno())
    print(json.dumps(data), flush=True)


def measure(stream):
    digest = hashlib.sha256()
    size = 0
    for block in iter(lambda: stream.read(CHUNK), b""):
        size += len(block)
        digest.update(block)
    return size, digest.hexdigest()


def verify():
    folder = Path(__file__).resolve().parent / "🗑️generated"
    data = json.loads((folder / "unmounted-rust-device-dec17.json").read_text())
    archive = folder / "unmounted-rust-device-dec17.img.gz"
    expected = SIZE, data["sha256"]
    if data["size"] != SIZE or data["volumeUuid"] != UUID or archive.stat().st_size != data["archiveBytes"]:
        raise RuntimeError("The preservation receipt no longer describes the archive")
    original_device()

    def from_archive():
        with subprocess.Popen(("/usr/bin/gzip", "-dc", archive), stdout=subprocess.PIPE) as gzip_command:
            result = measure(gzip_command.stdout)
            if gzip_command.wait():
                raise RuntimeError("Independent gzip decoder rejected the archive")
            return result

    def from_device():
        flags = os.O_RDONLY | os.O_NOFOLLOW
        with os.fdopen(os.open(RAW, flags), "rb", buffering=0) as source:
            if os.fstat(source.fileno()).st_rdev != 16777256:
                raise RuntimeError("The original raw device changed")
            return measure(source)

    with ThreadPoolExecutor(2) as pool:
        decoded, original = [pool.submit(read) for read in (from_archive, from_device)]
        if decoded.result() != expected or original.result() != expected:
            raise RuntimeError("Independent archive and repeated source digests must match")
    original_device()
    print(json.dumps({"verifiedBytes": SIZE, "sha256": data["sha256"], "volumeUuid": UUID}), flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--verify"]:
        verify()
    elif not sys.argv[1:]:
        main()
    else:
        raise ValueError("Unexpected preservation arguments")
