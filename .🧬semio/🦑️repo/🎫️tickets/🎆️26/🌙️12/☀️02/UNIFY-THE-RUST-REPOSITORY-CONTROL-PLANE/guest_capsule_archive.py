"""📦 Preserve verified boot capsules as independently reassembled deterministic layers."""

import argparse
from contextlib import contextmanager
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile

GENERATED = Path(__file__).resolve().parent / "🗑️generated"
STORE = GENERATED / "linux-guest"
RETIRED = {"08036a712e99", "1face312a068", "2e781fcb8680", "9d433f7208eb", "e8bcdda6eb91", "5aaddb279f60", "5d38db57cbdb", "6eb4b878316c", "99f03212fd14", "cfc0b5c09aaf"}
PART_NAMES = ("base", "run", "ubuntu")
CHUNK = 1 << 20


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def regular(path):
    info = path.lstat()
    if path.resolve(strict=True) != path or not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise ValueError(f"Expected a single physical file: {path}")
    return info


@contextmanager
def publish(path, expected=None):
    descriptor, name = tempfile.mkstemp(dir=path.parent, prefix=".capsule-")
    temporary = Path(name)
    try:
        with os.fdopen(descriptor, "wb") as stream:
            yield stream
            stream.flush()
            os.fsync(stream.fileno())
        os.chmod(temporary, 0o444)
        if expected is not None and sha(temporary) != expected:
            raise ValueError("Published capsule content differs")
        os.replace(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)


def consume(source, amount, sink=None):
    digest = hashlib.sha256()
    while amount:
        chunk = source.read(min(amount, CHUNK))
        if not chunk:
            raise ValueError("Truncated capsule segment")
        amount -= len(chunk)
        digest.update(chunk)
        if sink is not None:
            sink.write(chunk)
    return digest.hexdigest()


def share_component(source, path, digest):
    if sys.platform != "darwin":
        return False
    clone = ctypes.CDLL(None, use_errno=True).clonefile
    clone.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32]
    clone.restype = ctypes.c_int
    with tempfile.TemporaryDirectory(prefix="clone-", dir=path.parent) as directory:
        candidate = Path(directory) / "component"
        if clone(os.fsencode(source), os.fsencode(candidate), 0):
            code = ctypes.get_errno()
            if code in {errno.ENOTSUP, errno.EXDEV}:
                return False
            raise OSError(code, os.strerror(code), source)
        if regular(candidate).st_ino == regular(source).st_ino or sha(candidate) != digest:
            raise ValueError("An independently writable exact capsule component clone is required")
        os.chmod(candidate, 0o444)
        os.replace(candidate, path)
    return True


def component(directory, source, digest, size):
    path = directory / digest
    if not path.exists() and not share_component(source, path, digest):
        with publish(path) as output, source.open("rb") as stream:
            if consume(stream, size, output) != digest or stream.read(1):
                raise ValueError("Shared capsule component changed")
    if regular(path).st_size != size or sha(path) != digest:
        raise ValueError("Archived shared capsule component failed verification")


def parts(path):
    recipe_path = path.with_suffix(".archive.json")
    if regular(recipe_path).st_size > 8192:
        raise ValueError("Capsule recipe exceeds its bound")
    recipe = json.loads(recipe_path.read_bytes())
    if set(recipe) != {"version", "sha256", "bytes", "source", "receipt", "parts"} or recipe["version"] != 1:
        raise ValueError("Invalid capsule archive recipe")
    entries = recipe["parts"]
    if len(entries) != 3 or tuple(entry["name"] for entry in entries) != PART_NAMES:
        raise ValueError("Invalid capsule archive sequence")
    cut = recipe["source"][:12]
    if cut not in RETIRED:
        raise ValueError("Archived Source is outside the retired set")
    record = GENERATED / "routes" / (cut + "-linux-capsule-verified.json")
    receipt = json.loads(record.read_bytes())
    if (recipe["receipt"] != sha(record) or receipt["source"] != recipe["source"]
            or receipt["capsuleSha256"] != recipe["sha256"] or Path(receipt["serial"]) != path.with_name("serial.log")):
        raise ValueError("Capsule recipe is not bound to the independent receipt")
    archive = STORE / "archive"
    sources = []
    for entry in entries:
        digest, size = entry["sha256"], entry["bytes"]
        if not re.fullmatch(r"[a-f0-9]{64}", digest) or type(size) is not int or not 0 < size < 1 << 30:
            raise ValueError("Invalid capsule part extent or identity")
        component_path = archive / digest
        if regular(component_path).st_size != size:
            raise ValueError("Capsule part extent differs")
        sources.append((component_path, size, digest))
    if sum(size for _, size, _ in sources) != recipe["bytes"]:
        raise ValueError("Archived capsule extent differs")
    return recipe, sources


def restore(path, output):
    recipe, sources = parts(path)
    with publish(output, recipe["sha256"]) as target:
        for component_path, size, digest in sources:
            with component_path.open("rb") as source:
                if consume(source, size, target) != digest or source.read(1):
                    raise ValueError("Archived capsule component changed")
    return recipe


@contextmanager
def capsule_file(path):
    if path.exists():
        yield path
        return
    with tempfile.TemporaryDirectory(prefix="roundtrip-", dir=STORE) as directory:
        reconstructed = Path(directory) / "probe-initrd"
        restore(path, reconstructed)
        yield reconstructed


def pack(path, record, base, tail):
    archive = STORE / "archive"
    archive.mkdir(exist_ok=True)
    if archive.resolve(strict=True) != archive:
        raise ValueError("Physical ticket capsule archive required")
    raw = regular(path)
    receipt = json.loads(record.read_bytes())
    source = receipt["source"]
    if (source[:12] not in RETIRED or record.name != source[:12] + "-linux-capsule-verified.json"
            or receipt["exit"] != 0 or receipt["virtualizerExit"] != 0 or receipt["failures"]
            or Path(receipt["serial"]) != path.with_name("serial.log") or sha(Path(receipt["serial"])) != receipt["serialSha256"]
            or sha(path) != receipt["capsuleSha256"]):
        raise ValueError("Original accepted guest custody required")
    first, last = regular(base).st_size, regular(tail).st_size
    middle = raw.st_size - first - last
    if not 0 < middle < 1 << 29:
        raise ValueError("Unexpected guest layer extent")
    with path.open("rb") as source_file:
        known_base = consume(source_file, first)
        run = consume(source_file, middle)
        known_tail = consume(source_file, last)
        if source_file.read(1):
            raise ValueError("Capsule has unexpected trailing bytes")
    component(archive, base, known_base, first)
    component(archive, tail, known_tail, last)
    run_path = archive / run
    if not run_path.exists():
        with publish(run_path) as output, path.open("rb") as source_file:
            source_file.seek(first)
            if consume(source_file, middle, output) != run:
                raise ValueError("Capture layer changed")
    recipe = {"version": 1, "sha256": receipt["capsuleSha256"], "bytes": raw.st_size,
              "source": source, "receipt": sha(record), "parts": [
                  {"name": name, "sha256": digest, "bytes": size}
                  for name, digest, size in zip(PART_NAMES, (known_base, run, known_tail), (first, middle, last))]}
    with publish(path.with_suffix(".archive.json")) as output:
        output.write((json.dumps(recipe, indent=2) + "\n").encode())
    return raw, recipe


def free():
    return shutil.disk_usage(STORE).free


def idle(path, identity):
    def fingerprint(info):
        return (info.st_dev, info.st_ino, info.st_mode, info.st_nlink, info.st_size, info.st_mtime_ns, info.st_ctime_ns)

    if fingerprint(regular(path)) != fingerprint(identity):
        raise ValueError("Original capsule changed during verification")
    opened = subprocess.run(["/usr/sbin/lsof", "-t", "--", path], capture_output=True, timeout=30)
    if opened.returncode != 1 or opened.stdout or opened.stderr:
        raise ValueError("The original capsule may still be open")
    processes = subprocess.check_output(["/bin/ps", "-axo", "pid=,command="], text=True, timeout=10)
    for row in processes.splitlines():
        pid, _, command = row.strip().partition(" ")
        if pid and int(pid) != os.getpid() and str(path.parent) in command:
            raise ValueError("A live command still names the capsule workspace")
    if fingerprint(regular(path)) != fingerprint(identity):
        raise ValueError("Original capsule changed while checking readers")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--retire", action="store_true")
    parser.add_argument("--share", action="store_true")
    parser.add_argument("--cut", choices=sorted(RETIRED), action="append")
    parser.add_argument("--restore", nargs=2, metavar=("QUALIFICATION", "OUTPUT"), type=Path)
    args = parser.parse_args()
    if args.restore:
        original, output = (path.absolute() for path in args.restore)
        if not output.is_relative_to(GENERATED) or not output.parent.resolve(strict=True).is_relative_to(GENERATED) or output.exists():
            raise ValueError("An unused output path under ticket generated files is required")
        print(json.dumps(restore(original.with_name("probe-initrd"), output)))
        return
    before = free()
    lock = STORE / ".capsule-archive.lock"
    lock.mkdir()
    try:
        if args.share:
            for source in (STORE/"initramfs", GENERATED/"devcontainer-base/rootfs.cpio.gz"):
                size = regular(source).st_size
                digest = sha(source)
                path = STORE / "archive" / digest
                if regular(path).st_size != size or sha(path) != digest:
                    raise ValueError("Existing archived component differs before sharing")
                print(json.dumps({"component": digest, "bytes": size, "shared":share_component(source, path, digest)}), flush=True)
            print(json.dumps({"freeBefore": before, "freeAfter": free()}))
            return
        for cut in sorted(set(args.cut) if args.cut else RETIRED):
            record = GENERATED / "routes" / (cut + "-linux-capsule-verified.json")
            serial = Path(json.loads(record.read_bytes())["serial"])
            path = serial.with_name("probe-initrd")
            if path.parent.parent != STORE or not path.parent.name.startswith("release-linux-"):
                raise ValueError("Unexpected original capsule path")
            if not path.exists():
                with capsule_file(path) as reconstructed:
                    print(json.dumps({"verifiedExistingArchive": cut, "sha256": sha(reconstructed)}), flush=True)
                continue
            raw, recipe = pack(path, record, STORE/"initramfs", GENERATED/"devcontainer-base/rootfs.cpio.gz")
            with tempfile.TemporaryDirectory(prefix="roundtrip-", dir=STORE) as directory:
                restored = Path(directory) / "capsule"
                assert restore(path, restored) == recipe
                assert sha(restored) == sha(path) == recipe["sha256"]
            if args.retire:
                idle(path, raw)
                path.unlink()
            print(json.dumps({"source": cut, "sha256": recipe["sha256"], "originalBytes": raw.st_size,
                              "uniqueBytes": recipe["parts"][1]["bytes"], "retired": args.retire}), flush=True)
    finally:
        lock.rmdir()
    print(json.dumps({"freeBefore": before, "freeAfter": free()}))


if __name__ == "__main__":
    main()
