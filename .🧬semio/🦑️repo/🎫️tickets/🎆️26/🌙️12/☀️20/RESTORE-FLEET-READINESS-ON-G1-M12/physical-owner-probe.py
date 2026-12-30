"""🧪 Exercise actual TS and Rust kernel lock contention on ticket scratch paths."""

from contextlib import contextmanager
import errno
import fcntl
import hashlib
from pathlib import Path
import os
import select
import subprocess
import tempfile

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
RUST = OUTPUT / "native-owner-lock-probe"
PIN = "cac15bf22d8bca1f973c0fd26a96b391c96fd5e92b9fcb77cbb22c06e36c4eca"
BACKEND = Path("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts")
BUN = ["repo","tools","exec","--light","bun","--",str(TICKET/"physical-owner-probe.ts"),str(BACKEND)]


def line(process):
    """⏱️ Bound the protocol read without assuming a hung child has stopped."""
    if not select.select([process.stdout], [], [], 8)[0]:
        raise TimeoutError("owned scratch process response timed out")
    return process.stdout.readline().strip()


@contextmanager
def owner(command, path):
    """🔐 Start and clean up only the probe processes created for this scratch case."""
    with subprocess.Popen([*command,str(path)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, text=True) as process:
        try:
            yield process
        finally:
            if process.poll() is None:
                process.stdin.close()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)


def send(process, request):
    """📨 Dispatch one bounded command to the owned probe."""
    process.stdin.write(request + "\n")
    process.stdin.flush()


def held(path):
    """🔎 Independently query whether the kernel lock is held on this pathname."""
    with path.open("rb+") as f:
        try:
            fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB)
        except OSError as error:
            if error.errno in (errno.EAGAIN,errno.EACCES):
                return True
            raise
        return False


def provision(path):
    """📌 Create a scratch lock once without replacing an earlier inode."""
    fd=os.open(path,os.O_CREAT|os.O_EXCL|os.O_RDWR,0o600)
    os.close(fd)


def main():
    """🧭 Check mixed runtime contention, replacement detection and process-exit release."""
    if hashlib.sha256(RUST.read_bytes()).hexdigest()!=PIN:
        raise ValueError("stored Rust lock executable does not have the reviewed identity")
    native=[str(RUST),"hold"]
    with tempfile.TemporaryDirectory(prefix="ph-",dir=OUTPUT) as scratch:
        root=Path(scratch); lock=root/"lock"; displaced=root/"original"
        provision(lock)
        with owner(BUN,lock) as ts:
            assert line(ts)=="locked" and held(lock)
            with owner(native,lock) as rust:
                assert line(rust).startswith("busy:")
            send(ts,"check")
            assert line(ts)=="verified"
            lock.rename(displaced)
            provision(lock)
            send(ts,"check")
            assert line(ts)=="unverified"
            with owner(native,lock) as rust:
                assert line(rust)=="locked" and held(lock) and held(displaced)
                send(rust,"release")
                assert rust.wait(timeout=5)==0
            lock.unlink()
            displaced.rename(lock)
            send(ts,"check")
            assert line(ts)=="verified"
            send(ts,"release")
            assert ts.wait(timeout=5)==0 and not held(lock)
        with owner(native,lock) as rust:
            assert line(rust)=="locked"
            with owner(BUN,lock) as ts:
                assert line(ts)=="busy" and ts.wait(timeout=5)==0
            send(rust,"release")
            assert rust.wait(timeout=5)==0
        with owner(BUN,lock) as ts:
            assert line(ts)=="locked" and held(lock)
            send(ts,"exit-without-close")
            assert ts.wait(timeout=5)==44 and not held(lock)
    print("both contention directions, physical identity refusal and exit release passed")


if __name__=="__main__":
    main()
