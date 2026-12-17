"""🗜️ Preserves old managed run output in verified gzip archives and keeps readable endpoints."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import tempfile
import time

ID = re.compile(r"\d{8}T\d{9}Z-\d+-[a-z0-9]+")
BYTES = 1024 ** 2

def allocated(info):
    return getattr(info, 'st_blocks', (info.st_size + 511) // 512) * 512

def fingerprint(info):
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns

def eligible(directory, cutoff):
    if not ID.fullmatch(directory.name) or directory.is_symlink() or not directory.is_dir():
        return None
    record = directory / "run.json"
    output = directory / "output.log"
    try:
        info = output.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_size < BYTES or info.st_mtime >= cutoff:
            return None
        if not stat.S_ISREG(record.lstat().st_mode):
            return None
        receipt = json.loads(record.read_text())
        if (receipt.get("id") != directory.name or receipt.get("state") not in {"failed", "finished"}
                or type(receipt.get("exitCode")) is not int or receipt["finishedAtMs"] >= cutoff * 1000):
            return None
    except (OSError, ValueError, KeyError, TypeError):
        return None
    return info

def digest(stream, sink=None):
    checksum = hashlib.sha256()
    for block in iter(lambda: stream.read(BYTES), b""):
        checksum.update(block)
        if sink is not None:
            sink.write(block)
    return checksum.digest()

def pack(directory, scratch, cutoff, original):
    source = directory / "output.log"
    archive = directory / "output.log.gz"
    if archive.exists() or archive.is_symlink():
        return 0
    compressed = scratch / "output.log.gz"
    excerpt = scratch / "output.log"
    try:
        with source.open("rb") as raw, gzip.open(compressed, "wb", compresslevel=1) as zipped:
            if fingerprint(os.fstat(raw.fileno())) != fingerprint(original):
                return 0
            signature = digest(raw, zipped)
            raw.seek(0)
            head = raw.read(32 * 1024)
            raw.seek(-64 * 1024, os.SEEK_END)
            tail = raw.read()
        with gzip.open(compressed, "rb") as zipped:
            if digest(zipped) != signature:
                raise RuntimeError(f"archive verification failed for {directory.name}")
        info = eligible(directory, cutoff)
        if info is None or fingerprint(info) != fingerprint(original):
            return 0
        excerpt.write_bytes(head + b"\n\n[Full managed run output is available in output.log.gz.]\n\n" + tail)
        os.chmod(compressed, stat.S_IMODE(original.st_mode))
        os.chmod(excerpt, stat.S_IMODE(original.st_mode))
        for file in (compressed, excerpt):
            os.utime(file, ns=(original.st_atime_ns, original.st_mtime_ns))
            with file.open("rb") as prepared:
                os.fsync(prepared.fileno())
        os.link(compressed, archive)
        os.replace(excerpt, source)
        return allocated(original) - allocated(archive.stat()) - allocated(source.stat())
    finally:
        compressed.unlink(missing_ok=True)
        excerpt.unlink(missing_ok=True)

def selftest(scratch):
    old = time.time() - 3 * 86400
    cutoff = time.time() - 2 * 86400
    sample = b"start\n" + b"compiler output\n" * 100_000 + b"\nend\n"
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        test = Path(work)
        run = test / "20261208T162928899Z-50592-9mial5"
        run.mkdir()
        (run / "run.json").write_text(json.dumps({"id": run.name, "state": "running", "finishedAtMs": 0, "exitCode": 1}))
        source = run / "output.log"
        source.write_bytes(sample)
        os.utime(source, (old, old))
        assert eligible(run, cutoff) is None
        (run / "run.json").write_text(json.dumps({"id": run.name, "state": "failed", "finishedAtMs": int(old * 1000), "exitCode": 1}))
        before = eligible(run, cutoff)
        assert before is not None
        assert pack(run, test, cutoff, before) > 0
        assert gzip.decompress((run / "output.log.gz").read_bytes()) == sample
        assert source.read_bytes().startswith(b"start\n") and source.read_bytes().endswith(b"\nend\n")
        assert eligible(run, cutoff) is None
    print("Verified archive round trip, terminal receipt gate, and readable log endpoints.")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", type=Path)
    parser.add_argument("scratch", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    args.scratch.mkdir(parents=True, exist_ok=True)
    selftest(args.scratch)
    cutoff = time.time() - 2 * 86400
    rows = [(p, info) for p in args.runs.iterdir() if (info := eligible(p, cutoff))]
    rows.sort(key=lambda row: row[1].st_size, reverse=True)
    totals = [0, 0]
    with tempfile.TemporaryDirectory(dir=args.scratch) as work:
        scratch = Path(work)
        if scratch.stat().st_dev != args.runs.stat().st_dev:
            raise RuntimeError("archive staging must share the run log volume")
        for path, info in rows:
            if not args.apply:
                break
            if shutil.disk_usage(args.runs).free >= 4 * 1024 * BYTES:
                break
            recovered = pack(path, scratch, cutoff, info)
            if recovered:
                totals[0] += 1
                totals[1] += recovered
    print(json.dumps({"candidate_logs": len(rows), "candidate_bytes": sum(allocated(i) for _, i in rows),
                      "archived_logs": totals[0], "recovered_bytes": totals[1]}))

if __name__ == "__main__":
    main()
