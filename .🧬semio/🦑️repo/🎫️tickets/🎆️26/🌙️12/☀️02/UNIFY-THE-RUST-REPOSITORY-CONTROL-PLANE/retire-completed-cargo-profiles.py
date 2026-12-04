"""🗑️ Retires only reproducible intermediates from completed, exclusively locked ticket profiles."""
from contextlib import ExitStack
from pathlib import Path
import fcntl
import json
import shutil
import uuid

base = Path(__file__).resolve().parent / "🗑️generated"
before = shutil.disk_usage(base).free
removed = []
for target, mode in [("cross-aarch64-unknown-linux-musl", "debug"), ("cross-x86_64-pc-windows-gnu", "debug"), ("linux-queue-interop","debug"), ("doc-corpus-target", "debug"), ("optimized", "release"), ("linux-guest/build", "debug")]:
    root = base / target
    assert root.resolve() == root and (root / "CACHEDIR.TAG").is_file()
    host = root / mode
    profiles = [host] + sorted(p for p in root.glob("*/" + mode) if p.is_dir())
    with ExitStack() as locks:
        try:
            for profile in profiles:
                assert profile.resolve() == profile
                for path in sorted(profile.glob(".cargo*lock")):
                    fd = locks.enter_context(path.open("rb"))
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            continue
        for profile in profiles:
            for name in ["incremental", "build", "deps", ".fingerprint"]:
                folder = profile / name
                if folder.is_dir() and folder.resolve() == folder:
                    retired = base / ("retired-profile-" + uuid.uuid4().hex)
                    folder.rename(retired)
                    shutil.rmtree(retired)
                    removed.append(str(folder.relative_to(base)))
    if shutil.disk_usage(base).free >= 17 * 2**30:
        break
after = shutil.disk_usage(base).free
print(json.dumps({"freeBefore": before, "freeAfter": after, "removed": removed}))
