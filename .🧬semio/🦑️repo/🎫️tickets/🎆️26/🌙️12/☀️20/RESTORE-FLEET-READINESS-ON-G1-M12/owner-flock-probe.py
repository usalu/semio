"""🔒️ Probe advisory lock identity and process exit using only ticket scratch files."""
import fcntl
import pathlib
import subprocess
import sys
import tempfile


def worker(path):
    with open(path, "a+b") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print("busy", flush=True)
            return
        print("locked", flush=True)
        sys.stdin.readline()


def start(path):
    process = subprocess.Popen([sys.executable, __file__, "worker", str(path)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    return process, process.stdout.readline().strip()


def release(process):
    process.communicate("release\n", timeout=5)
    assert process.returncode == 0


def main():
    generated = pathlib.Path(__file__).parent / "🗑️generated"
    with tempfile.TemporaryDirectory(prefix="owner-fence-", dir=generated) as directory:
        path = pathlib.Path(directory) / "owner.lock"
        a, state = start(path)
        assert state == "locked"
        b, state = start(path)
        assert state == "busy"
        release(b)
        before = path.stat().st_ino
        path.unlink()
        c, state = start(path)
        assert state == "locked" and path.stat().st_ino != before
        release(c)
        release(a)
        d, state = start(path)
        assert state == "locked"
        d.kill()
        d.wait(timeout=5)
        e, state = start(path)
        assert state == "locked"
        release(e)
    print("same inode excludes owner; unlink permits second owner; killed owner releases lock")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        worker(sys.argv[2])
    else:
        main()
