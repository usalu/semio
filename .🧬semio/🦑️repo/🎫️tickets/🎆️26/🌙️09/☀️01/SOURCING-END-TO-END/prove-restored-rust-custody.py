import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import stat
import subprocess
import sys


HERE = Path(__file__).resolve().parent
WORKSPACE = HERE.parents[6]
GENERATED = HERE / "🗑️generated"
REQUEST = GENERATED / "restore-mounted-rust-dec17.request.json"
CHECKPOINT = GENERATED / "rust-restored-custody-dec17.json"
RUST = WORKSPACE / ".cache/b/r"
CUT = "c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0"
PRODUCT_KEY = "c2bbd7f46d435880fd254c50a7b866877fe0d331c03551b094a5c1bb4955c0f3"
UUID = "363DD4E5-D78F-43AE-B515-D313F8D2C4F9"


def describe(record):
    return [record.st_dev, record.st_ino]


def bytes_of(path, maximum):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb") as source:
        info = os.fstat(source.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_size > maximum:
            raise RuntimeError(f"Exact regular receipt required at {path.name}")
        return source.read(maximum + 1)


def volume_identity(mount):
    data = plistlib.loads(subprocess.check_output(("/usr/sbin/diskutil", "info", "-plist", mount), timeout=15))
    node = data.get("DeviceNode", "")
    if not re.fullmatch(r"/dev/disk[0-9]+s[0-9]+", node):
        raise RuntimeError("Published APFS device node required")
    device = Path(node).lstat()
    if (data.get("VolumeUUID"), data.get("FilesystemName"), data.get("MountPoint"), data.get("WritableVolume")) != (UUID, "Case-sensitive APFS", str(mount), True):
        raise RuntimeError("Published case-sensitive writable Rust volume required")
    if not stat.S_ISBLK(device.st_mode) or device.st_rdev != mount.lstat().st_dev:
        raise RuntimeError("Published mount and device differ")


def observe():
    mount, backing = RUST / "m", RUST / "fixed.dmg"
    lane = mount / "u/l/qc2bbd7"
    holder_dir = lane / "v"
    envelope_info, backing_info, mount_info, lane_info = (path.lstat() for path in (RUST, backing, mount, lane))
    if not all(stat.S_ISDIR(info.st_mode) for info in (envelope_info, mount_info, lane_info)):
        raise RuntimeError("Published physical Rust directories required")
    if not stat.S_ISREG(backing_info.st_mode) or backing_info.st_nlink != 1 or backing_info.st_ino == 393100233:
        raise RuntimeError("New single-link Native backing required")
    if backing_info.st_dev != envelope_info.st_dev or backing_info.st_dev == mount_info.st_dev:
        raise RuntimeError("Restored backing and mount geometry differ")
    authored_bytes = bytes_of(RUST / "image.json", 4096)
    authored = json.loads(authored_bytes)
    if (authored["dev"], authored["ino"], authored["size"]) != (*describe(backing_info), backing_info.st_size):
        raise RuntimeError("Native receipt disagrees with the restored backing")
    if (authored["maximumPhysicalBytes"], authored["filesystemBytes"]) != (20401094656, 20400046080):
        raise RuntimeError("Restored native geometry differs")
    product = json.loads(bytes_of(lane / "product.json", 4096))
    marker = json.loads(bytes_of(lane / "semio-snapshot-root.json", 4096))
    retained = Path("/Users/ueli/.lv/o/3f08/c/c12174b71443")
    if (product["key"], marker["root"], lane_info.st_dev, lane_info.st_ino) != (PRODUCT_KEY, str(retained), mount_info.st_dev, 2540922):
        raise RuntimeError("Exact restored compiler lane required")
    if hashlib.sha256((retained / ".snapshot.rows").read_bytes()).hexdigest() != CUT or any(holder_dir.iterdir()):
        raise RuntimeError("Restored source proof or lane custody changed")
    volume_identity(mount)
    return {
        "version": 1, "envelope": describe(envelope_info), "mount": describe(mount_info),
        "backing": [*describe(backing_info), backing_info.st_size], "lane": describe(lane_info),
        "receiptSha256": hashlib.sha256(authored_bytes).hexdigest(),
    }


def check_run(run_id):
    if not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", run_id):
        raise ValueError("Exact restore run identifier required")
    run = json.loads(bytes_of(WORKSPACE / ".cache/f/runs" / run_id / "run.json", 2**20))
    expected = f"repo run repo-cache-recovery:restore-mounted-rust -- {REQUEST.relative_to(WORKSPACE)}"
    if (run["id"], run["state"], run["exitCode"], run["command"]) != (run_id, "finished", 0, expected):
        raise RuntimeError("Successful exact Native restore run required")


def verify_checkpoint():
    checkpoint = json.loads(bytes_of(CHECKPOINT, 4096))
    run_id = checkpoint.pop("run")
    check_run(run_id)
    if observe() != checkpoint:
        raise RuntimeError("Published restored Rust custody changed")
    return checkpoint


def prove(run_id):
    check_run(run_id)
    evidence = {"run": run_id, **observe()}
    with CHECKPOINT.open("x", encoding="utf-8") as result:
        result.write(json.dumps(evidence) + "\n")
        result.flush()
        os.fsync(result.fileno())
    return evidence


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise ValueError("One restore run required")
    print(json.dumps(prove(sys.argv[1])), flush=True)
