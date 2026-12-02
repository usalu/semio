"""🗄️ Restore complete path-safe native check units from the verified Linux Cargo cache."""

from argparse import ArgumentParser
from collections import defaultdict
from contextlib import ExitStack
from decimal import Decimal
import fcntl
import os
from pathlib import Path
import tarfile
import tempfile


def inventory(archive, destination, depth=2):
    units = defaultdict(list)
    for member in archive:
        path = Path(member.name)
        if path.is_absolute() or ".." in path.parts:
            raise ValueError(f"Unexpected cache member {member.name}")
        if len(path.parts) < depth:
            if not member.isdir():
                raise ValueError(f"Unexpected cache parent {member.name}")
            continue
        if not (member.isdir() or member.isfile()):
            raise ValueError(f"Unexpected cache member type {member.name}")
        unit = Path(*path.parts[:depth])
        units[unit].append(member)
    return {
        unit: members for unit, members in units.items()
        if all(len(str(destination / member.name)) <= 256 for member in members)
    }, len(units)


def restore(archive, units, destination, temporary):
    restored = 0
    for unit, members in units.items():
        target = destination / unit
        if target.exists():
            continue
        if os.statvfs(destination).f_favail < 16000:
            print("Stopping cache restoration at the inode floor", flush=True)
            break
        with tempfile.TemporaryDirectory(dir=temporary) as staging:
            stage = Path(staging)
            archive.extractall(stage, members=members, filter="data")
            for member in reversed(members):
                seconds = Decimal(member.pax_headers.get("mtime", str(member.mtime)))
                timestamp = int(seconds * 1_000_000_000)
                os.utime(stage / member.name, ns=(timestamp, timestamp))
            target.parent.mkdir(parents=True, exist_ok=True)
            (stage / unit).rename(target)
        restored += 1
    return restored


parser = ArgumentParser()
parser.add_argument("--restore", action="store_true")
parser.add_argument("--browser", action="store_true")
options = parser.parse_args()
generated = Path(__file__).resolve().parent / "🗑️generated"
if options.browser:
    lane = generated / "current-wasm"
    profiles = ("prototype", "wasm32-unknown-unknown/prototype")
    archives = (
        (generated / "browser-host-compiler-cache-verified-dec02.tar", lane / "b/prototype"),
        (generated / "browser-target-compiler-cache-verified-dec02.tar", lane / "b/wasm32-unknown-unknown/prototype"),
    )
    locks = [lane / prefix / profile / lock for profile in profiles for prefix, lock in
             (("b", ".cargo-build-lock"), ("t", ".cargo-artifact-lock"), ("t", ".cargo-lock"))]
    depth = 3
else:
    lane = generated / "n2"
    archives = ((generated / "native-n2-metadata-only-verified-dec02.tar", lane / "b/debug/build"),)
    locks = [lane / "b/debug/.cargo-build-lock", lane / "t/debug/.cargo-artifact-lock", lane / "t/debug/.cargo-lock"]
    depth = 2
with ExitStack() as stack:
    if options.restore:
        for path in locks:
            lock = stack.enter_context(path.open("rb"))
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    for archive_path, destination in archives:
        archive = stack.enter_context(tarfile.open(archive_path))
        units, total = inventory(archive, destination, depth)
        missing = {unit: members for unit, members in units.items() if not (destination / unit).exists()}
        print(f"{archive_path.name}: {len(units)} of {total} archived units fit the path limit; {len(missing)} are absent", flush=True)
        if options.restore:
            print(f"Restored {restore(archive, missing, destination, generated)} complete units", flush=True)
