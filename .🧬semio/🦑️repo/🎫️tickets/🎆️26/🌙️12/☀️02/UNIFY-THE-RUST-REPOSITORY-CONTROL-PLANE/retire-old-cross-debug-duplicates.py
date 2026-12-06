"""🧹 Retire two replaceable debug linker outputs with byte-identical retained counterparts."""

from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys

sys.dont_write_bytecode = True
from cross_target_cache import cache_lock

base = Path(__file__).resolve().parent/"🗑️generated"
entry = base/"entry"
witnesses = [
    ("279a1210177f", "x86_64-pc-windows-gnullvm", "repo-ad5d22b832d88b41.exe", "repo.exe",
     "3390f242df70414acb39c028f03fc46b5e47e413b9644bbaebebc3c5abf5c332"),
    ("20fd458c9685", "aarch64-unknown-linux-musl", "repo-eb52d607c4cb9ab1", "repo",
     "0a40227532ab19e7bcc32a1b693b02285bfcdc7c6b660f2cfc076f11f43d9399"),
]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


before = shutil.disk_usage(base).free
retired = []
for cut, target, artifact, name, expected in witnesses:
    namespace = entry/"sealed"/cut
    profile = namespace/target/"debug"
    duplicate, original = profile/"deps"/artifact, profile/name
    with ExitStack() as locks:
        for directory in (entry/"debug", namespace/"debug", profile):
            for name in (".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"):
                guard = directory/name
                assert stat.S_ISREG(guard.lstat().st_mode) and guard.resolve() == guard
                locks.enter_context(cache_lock(guard))
        proof = duplicate.lstat()
        assert stat.S_ISREG(proof.st_mode) and proof.st_nlink == 1 and duplicate.resolve() == duplicate
        assert stat.S_ISREG(original.lstat().st_mode) and original.resolve() == original
        assert digest(duplicate) == expected == digest(original)
        busy = subprocess.run(["/usr/sbin/lsof","-nP","-a","-p",f"^{os.getpid()}","--",duplicate],
                              capture_output=True,timeout=10)
        assert busy.returncode == 1 and not busy.stdout and not busy.stderr
        running = subprocess.check_output(["/bin/ps","-axo","command="],text=True,timeout=10)
        assert str(namespace) not in running and proof == duplicate.lstat()
        duplicate.unlink()
        assert digest(original) == expected
        retired.append({"file":str(duplicate.relative_to(base)), "retained":str(original.relative_to(base)),
                        "reportedAllocatedBytes":proof.st_blocks*512, "sha256":expected})
        print(json.dumps(retired[-1]),flush=True)
print(json.dumps({"freeBefore":before, "freeAfter":shutil.disk_usage(base).free, "retired":retired}),flush=True)
