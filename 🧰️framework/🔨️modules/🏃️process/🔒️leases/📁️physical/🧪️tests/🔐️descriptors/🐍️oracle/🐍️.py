"""🔒 Check explicit owner release with the operating system's file-lock API."""
import errno
import os
from pathlib import Path
import tempfile

if os.name == "nt":
    import msvcrt
    def toggle(file, hold):
        file.seek(0)
        msvcrt.locking(file.fileno(),msvcrt.LK_NBLCK if hold else msvcrt.LK_UNLCK,1)
else:
    import fcntl
    def toggle(file, hold):
        fcntl.flock(file,fcntl.LOCK_EX|fcntl.LOCK_NB if hold else fcntl.LOCK_UN)

def attempt(file):
    try:
        toggle(file,True)
        return "acquired"
    except OSError as error:
        if error.errno in {errno.EACCES,errno.EAGAIN,errno.EDEADLK}:return "blocked"
        raise

if __name__=="__main__":
    fixture=Path(__file__).resolve().parents[2]/"🧫️fixtures/duplicate-descriptor.txt"
    with tempfile.TemporaryDirectory(dir=os.environ.get("SEMIO_TEST_ARTIFACT_DIR")) as root:
        path=Path(root)/"owner.lock"
        path.write_bytes(bytes(1))
        with path.open("r+b") as owner, path.open("r+b") as contender:
            toggle(owner,True)
            duplicate=os.dup(owner.fileno())
            try:
                held=attempt(contender)
                toggle(owner,False)
                assert [held,attempt(contender)]==fixture.read_text().splitlines()
            finally:
                os.close(duplicate)
