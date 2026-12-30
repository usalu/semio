"""🔑 Verify whether the lock remains held for the complete writer lifetime."""

from contextlib import ExitStack, contextmanager
import fcntl
from pathlib import Path
import select
import subprocess
import sys
import tempfile


def child(role, directory):
    """🔏 Cooperate only for the role assigned by the scratch test."""
    directory = Path(directory)
    with (directory / "owner.lock").open("a+b") as lock:
        if role != "unlocked-writer":
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                print("busy", flush=True)
                return
        print("ready", flush=True)
        if sys.stdin.readline().strip() == "write":
            with (directory / "events").open("a") as out:
                out.write(role + "\n")


@contextmanager
def process(role, directory):
    """🧰 Start a bounded scratch child and clean it up on every path."""
    call = [sys.executable, "-B", __file__, role, str(directory)]
    with subprocess.Popen(call, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as proc:
        try:
            readable, _, _ = select.select([proc.stdout], [], [], 5)
            if not readable:
                raise TimeoutError(role)
            yield proc, proc.stdout.readline().strip()
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait(timeout=5)


def verify():
    """🧪 Compare independent-helper and same-process writer ownership."""
    generated = Path(__file__).parent / "🗑️generated"
    with tempfile.TemporaryDirectory(prefix="owner-lifetime-", dir=generated) as scratch:
        root = Path(scratch)
        with ExitStack() as stack:
            helper, helper_status = stack.enter_context(process("helper", root))
            writer, writer_status = stack.enter_context(process("unlocked-writer", root))
            assert helper_status == writer_status == "ready"
            with process("next-owner", root) as (_, status):
                assert status == "busy"
            helper.kill()
            helper.wait(timeout=5)
            with process("next-owner", root) as (_, status):
                assert status == "ready"
                writer.communicate("write\n", timeout=5)
                assert writer.returncode == 0
                assert (root / "events").read_text() == "unlocked-writer\n"
        with process("locked-writer", root) as (writer, status):
            assert status == "ready"
            with process("next-owner", root) as (_, status):
                assert status == "busy"
            writer.kill()
            writer.wait(timeout=5)
        with process("next-owner", root) as (_, status):
            assert status == "ready"
            assert (root / "events").read_text() == "unlocked-writer\n"
    print("helper crash admitted next owner while detached writer still wrote; same-process lock prevented overlap")


if __name__ == "__main__":
    if len(sys.argv) == 1:
        verify()
    else:
        child(*sys.argv[1:])
