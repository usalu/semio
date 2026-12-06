"""🧹 Retire one superseded cross-target compiler namespace under its normal cache owner lock."""

from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
from cross_target_cache import cache_lock

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
linux = len(sys.argv) > 1 and sys.argv[1] == "--linux"
old, active, reference = sys.argv[2:] if linux else sys.argv[1:]
assert old != active and all(re.fullmatch(r"[a-f0-9]{16}", key) for key in (old, active))
platform, target, owner = ("linux", "aarch64-unknown-linux-musl", "verified-cargo") if linux else (
    "windows", "x86_64-pc-windows-gnullvm", "qualified")
base = generated / (platform + "-release") / owner
retiring = base / old
current = base / active
assert retiring.resolve(strict=True) == retiring and current.resolve(strict=True) == current
old_lock = base / (old + ".lock")
assert old_lock.is_file() and not old_lock.is_symlink()
assert shutil.rmtree.avoids_symlink_attacks

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def observed(key):
    return json.loads((base / (key + ".source.json")).read_bytes())

def free(path):
    stats = os.statvfs(path)
    return stats.f_bavail * stats.f_frsize

with ExitStack() as locks:
    locks.enter_context(cache_lock(old_lock))
    for profile in (retiring/"release", retiring/target/"release"):
        assert profile.resolve(strict=True) == profile
        for name in (".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"):
            path = profile/name
            assert path.is_file() and not path.is_symlink()
            locks.enter_context(cache_lock(path))
    old_source = observed(old)
    new_source = observed(active)
    proof = json.loads((generated / "routes" / reference).read_bytes())
    binary = Path(proof["binary"]).resolve(strict=True)
    assert old_source["registryKey"].startswith(old) and new_source["registryKey"].startswith(active)
    assert old_source["source"] == proof["cut"] and old_source["source"] != new_source["source"]
    assert binary.is_relative_to(base.parent / old_source["source"][:12])
    assert proof["target"] == target
    assert digest(binary) == proof["sha256"]
    handles = subprocess.run(["/usr/sbin/lsof", "-nP", "-a", "-p", f"^{os.getpid()}", "+D", str(retiring)],
                             capture_output=True, text=True, timeout=30)
    assert handles.returncode == 1 and not handles.stdout and not handles.stderr, handles.returncode
    process = subprocess.check_output(["ps", "-axo", "args="], text=True, timeout=10)
    assert not any(str(retiring) in row for row in process.splitlines())
    allocated = int(subprocess.check_output(["/usr/bin/du", "-sk", retiring], text=True, timeout=30).split()[0]) * 1024
    before = free(base)
    shutil.rmtree(retiring)
    after = free(base)
    assert not retiring.exists() and current.is_dir() and observed(active) == new_source
    assert digest(binary) == proof["sha256"]
    result = dict(retired=str(retiring), retained=str(current), priorSource=old_source["source"],
                  activeSource=new_source["source"], allocatedBytes=allocated, freeBeforeBytes=before,
                  freeAfterBytes=after, observedFreeDeltaBytes=after-before, preservedBinary=str(binary),
                  preservedSha256=proof["sha256"])
    receipt = generated / "routes" / (old + "-" + platform + "-intermediates-retired.json")
    receipt.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(result, ensure_ascii=False))
