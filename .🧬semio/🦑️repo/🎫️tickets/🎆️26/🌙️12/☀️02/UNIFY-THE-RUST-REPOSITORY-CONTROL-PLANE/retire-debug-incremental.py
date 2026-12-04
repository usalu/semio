"""🗑️ Retire only the build-locked native debug incremental directory in this ticket."""
from contextlib import ExitStack
from pathlib import Path
import fcntl
import shutil
import uuid

generated = Path(__file__).resolve().parent / "🗑️generated"
host = generated / "entry/debug"
profiles = [generated / "entry/aarch64-unknown-linux-musl/debug", host, generated / "entry/x86_64-pc-windows-gnu/debug"]
for profile in profiles:
    cache = profile / "incremental"
    if cache.resolve() != cache or not cache.is_dir():
        continue
    retired = generated / ("retired-inc-" + uuid.uuid4().hex)
    try:
        with ExitStack() as locks:
            guards = [host / ".cargo-artifact-lock", host / ".cargo-build-lock", host / ".cargo-lock"]
            if profile != host:
                guards.extend([profile / ".cargo-build-lock", profile / ".cargo-lock"])
            for guard in guards:
                lock = locks.enter_context(guard.open("rb"))
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            cache.rename(retired)
    except BlockingIOError:
        print("active build", profile)
        continue
    shutil.rmtree(retired)
    print("retired incremental cache",profile)
print("remaining MiB", shutil.disk_usage(generated).free // 2**20)
