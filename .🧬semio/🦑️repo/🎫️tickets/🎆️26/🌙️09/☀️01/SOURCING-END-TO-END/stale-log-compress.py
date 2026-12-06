#!/usr/bin/env python3
"""🗜️ Compress bounded, closed, stale generated logs only under disk pressure."""
import argparse
import gzip
import hashlib
import os
import re
import shutil
import stat
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent / "🗑️generated"
GIB = 1024 ** 3
TRIGGER = int(14.5 * GIB)
TARGET = 15 * GIB
MAX_SIZE = 256 * 1024 ** 2
SECONDS = 30
AGE = 48 * 3600
CHUNK = 1024 * 1024


def identity(st):
    return (st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns, st.st_mode, st.st_nlink)


def closed(path):
    if not shutil.which("lsof"):
        return False
    try:
        result = subprocess.run(["lsof", "-t", "--", str(path)], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=3)
        return result.returncode == 1 and not result.stderr
    except (OSError, subprocess.TimeoutExpired):
        return False


def allocated_bytes(info):
    blocks = getattr(info, "st_blocks", None)
    return info.st_size if blocks is None else blocks * 512


def allocation_unit(path):
    return os.statvfs(path).f_frsize if hasattr(os, "statvfs") else 0


def candidates(root, closed_logs=None):
    now = time.time()
    minimum = allocation_unit(root)
    result = []
    for path in root.iterdir():
        name = path.name.lower()
        if path.suffix.lower() not in (".log", ".txt", ".jsonl") or name == "presence-live-hub.log":
            continue
        if closed_logs is None:
            if "hub" in name or "sourcing" in name:
                continue
        elif path.name not in closed_logs:
            continue
        try:
            st = path.lstat()
            if not stat.S_ISREG(st.st_mode) or st.st_nlink != 1 or not 0 < st.st_size <= MAX_SIZE or now - st.st_mtime < AGE:
                continue
            blocks = allocated_bytes(st)
            if blocks > minimum and not path.with_name(path.name + ".gz").exists():
                result.append((-blocks, st.st_mtime_ns, path))
        except OSError:
            continue
    return [path for _, _, path in sorted(result)]


def compress(path, deadline):
    tmp = None
    try:
        initial = path.lstat()
        if not stat.S_ISREG(initial.st_mode) or initial.st_nlink != 1 or not 0 < initial.st_size <= MAX_SIZE or time.time() - initial.st_mtime < AGE or not closed(path):
            return False
        if allocated_bytes(initial) <= allocation_unit(path.parent) or shutil.disk_usage(path.parent).free < initial.st_size + CHUNK:
            return False
        fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
        with os.fdopen(fd, "rb") as source:
            if identity(os.fstat(source.fileno())) != identity(initial):
                return False
            tmp_fd, name = tempfile.mkstemp(prefix=".log-compress-", suffix=".tmp", dir=path.parent)
            tmp = Path(name)
            digest = hashlib.sha256()
            count = 0
            with os.fdopen(tmp_fd, "wb") as raw:
                with gzip.GzipFile(filename="", mode="wb", compresslevel=1, fileobj=raw, mtime=int(initial.st_mtime)) as out:
                    while True:
                        if time.monotonic() >= deadline or raw.tell() >= initial.st_size:
                            return False
                        data = source.read(CHUNK)
                        if not data:
                            break
                        digest.update(data)
                        count += len(data)
                        out.write(data)
                raw.flush()
                os.fsync(raw.fileno())
            if identity(os.fstat(source.fileno())) != identity(initial):
                return False
        archive_info = tmp.stat()
        if count != initial.st_size or archive_info.st_size >= initial.st_size or allocated_bytes(archive_info) >= allocated_bytes(initial):
            return False
        check = hashlib.sha256()
        checked = 0
        with gzip.open(tmp, "rb") as compressed:
            while True:
                if time.monotonic() >= deadline:
                    return False
                data = compressed.read(CHUNK)
                if not data:
                    break
                check.update(data)
                checked += len(data)
        if checked != count or check.digest() != digest.digest():
            return False
        os.chmod(tmp, stat.S_IMODE(initial.st_mode))
        os.utime(tmp, ns=(initial.st_atime_ns, initial.st_mtime_ns))
        archive = path.with_name(path.name + ".gz")
        if not closed(path) or identity(path.lstat()) != identity(initial):
            return False
        os.link(tmp, archive)
        if not closed(path) or identity(path.lstat()) != identity(initial):
            archive.unlink()
            return False
        path.unlink()
        return True
    except (OSError, EOFError, gzip.BadGzipFile):
        return False
    finally:
        if tmp is not None:
            tmp.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="enable compression under pressure")
    parser.add_argument("--closed-log", action="append", metavar="BASENAME", help="limit collection to a verified terminal run log")
    args = parser.parse_args()
    if args.closed_log and any(re.fullmatch(r"[a-zA-Z0-9._-]+", name) is None for name in args.closed_log):
        parser.error("--closed-log requires exact basenames")
    if ROOT.is_symlink() or not ROOT.is_dir():
        print("generated directory unavailable; no action")
        return
    free = shutil.disk_usage(ROOT).free
    if free >= TRIGGER:
        print("free space above trigger; no action")
        return
    eligible = candidates(ROOT, set(args.closed_log) if args.closed_log else None)
    if not args.apply:
        print(f"dry run: {len(eligible)} age/name/size candidates; open-file and scratch-space checks occur at apply")
        return
    deadline = time.monotonic() + SECONDS
    done = 0
    for path in eligible:
        if time.monotonic() >= deadline or shutil.disk_usage(ROOT).free >= TARGET:
            break
        if compress(path, deadline):
            done += 1
    print(f"compressed {done} files; stopped at target, candidate exhaustion, or work limit")


if __name__ == "__main__":
    main()
