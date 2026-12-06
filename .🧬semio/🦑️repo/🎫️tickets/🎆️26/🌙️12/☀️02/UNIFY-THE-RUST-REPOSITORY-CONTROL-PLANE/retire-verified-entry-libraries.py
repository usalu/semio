"""🧹 Retire superseded Cargo libraries while preserving all executable evidence."""
from collections import defaultdict
from contextlib import ExitStack
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import time

sys.dont_write_bytecode = True
from cross_target_cache import cache_lock

args = set(sys.argv[1:])
assert args <= {"--apply","--closed-link-derivatives"}
apply = "--apply" in args
link_derivatives = "--closed-link-derivatives" in args
generated = Path(__file__).resolve().parent / "🗑️generated"
profile = generated / "entry/debug"
deps = profile / "deps"
assert deps.resolve(strict=True) == deps
frozen = {
    generated / "accepted/a0e4c86a44329731-9753c4f5cd211533/repo":
        "a0e4c86a44329731c26d0ee4d6c1ca7b77c39a7c6a374898bfd62aa06d636714",
    generated / "cs/nested-syntax-342dafc50cde/repo":
        "342dafc50cde7cf371cb9ab5f394d62dacaab248e5861e25b19d5d435315d42d",
}
NAME = re.compile(r"(libsemio_[a-z0-9_]+)-([a-f0-9]{16})\.(rlib|rmeta)")


TEST_NAME = re.compile(r"(semio_[a-z0-9_]+|laws|repo)-([a-f0-9]{16})")


def verify_frozen():
    for path, digest in frozen.items():
        assert path.resolve(strict=True) == path and not path.is_relative_to(profile)
        with path.open("rb") as stream:
            assert file_digest(stream, "sha256").hexdigest() == digest


verify_frozen()
with ExitStack() as locks:
    for name in (".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"):
        guard = profile / name
        assert stat.S_ISREG(guard.lstat().st_mode) and guard.resolve(strict=True) == guard
        locks.enter_context(cache_lock(guard))
    running = subprocess.check_output(["/bin/ps", "-axo", "command="], timeout=10, text=True)
    assert not any(str(profile) in command and "rustc " in command for command in running.splitlines())
    open_files = subprocess.run(
        ["/usr/sbin/lsof", "-nP", "-a", "-p", f"^{os.getpid()}", "+D", str(deps)],
        capture_output=True, timeout=30
    )
    assert open_files.returncode == 1 and not open_files.stdout and not open_files.stderr
    variants = defaultdict(list)
    for path in deps.iterdir():
        name = (TEST_NAME if link_derivatives else NAME).fullmatch(path.name)
        if name is None:
            continue
        observed = path.lstat()
        if not stat.S_ISREG(observed.st_mode):
            continue
        if link_derivatives:
            if not observed.st_mode & stat.S_IXUSR:
                continue
            fingerprint = list(profile.joinpath(".fingerprint").glob("*-"+name[2]+"/test-*.json"))
            if len(fingerprint)!=1 or not fingerprint[0].is_file():
                continue
        variants[(name[1], None if link_derivatives else name[3])].append((observed.st_mtime_ns, path, observed))
    oldest_allowed = time.time_ns() - 15 * 60 * 1_000_000_000
    chosen = []
    volume = deps.stat().st_dev
    keep = 2 if link_derivatives else 1
    for files in variants.values():
        for modified, path, observed in sorted(files, reverse=True)[keep:]:
            if modified < oldest_allowed and observed.st_nlink == 1 and observed.st_dev == volume:
                chosen.append((path, observed))
    if link_derivatives:
        pinned = set()
        names = {path.name.encode():path for path,_ in chosen}
        documents = [*generated.parent.glob("*.md"),*generated.parent.glob("*.py"),
            *generated.parent.glob("*.ts"),*generated.joinpath("routes").glob("*.json")]
        for document in documents:
            if document.is_symlink() or document.stat().st_size>8*2**20:
                continue
            body = document.read_bytes()
            pinned.update(path for name,path in names.items() if name in body)
        chosen=[(path, observed) for path,observed in chosen if path not in pinned]
        for path in deps.glob("*.rcgu.o"):
            observed=path.lstat()
            if stat.S_ISREG(observed.st_mode) and observed.st_nlink==1 and observed.st_dev==volume and observed.st_mtime_ns<oldest_allowed:
                chosen.append((path,observed))
    before = shutil.disk_usage(deps).free
    rows = []
    for path, observed in chosen:
        assert path.lstat() == observed
        rows.append({"name": path.name, "allocatedBytes": observed.st_blocks * 512})
        if apply:
            path.unlink()
    after = shutil.disk_usage(deps).free
verify_frozen()
print(json.dumps({"applied": apply, "freeBefore": before, "freeAfter": after, "mode":"closed-link-derivatives" if link_derivatives else "libraries", "candidates": rows}))
