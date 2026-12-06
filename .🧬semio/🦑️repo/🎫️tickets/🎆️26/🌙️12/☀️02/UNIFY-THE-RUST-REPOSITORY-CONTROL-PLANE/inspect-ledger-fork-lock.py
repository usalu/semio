"""🔐 Observe whole-file locks held across fork before close-on-exec can take effect."""
import fcntl
import json
import os
from pathlib import Path
import select
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
if len(sys.argv) > 1 and sys.argv[1] == "--after-exec":
    ready, finish = (int(value) for value in sys.argv[2:])
    os.write(ready, b"e")
    os.read(finish, 1)
    raise SystemExit(0)

def can_lock(path):
    fd = os.open(path, os.O_RDWR | os.O_CLOEXEC)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return True
        except BlockingIOError:
            return False
    finally:
        os.close(fd)

def run(path, unlock):
    owner = os.open(path, os.O_RDWR | os.O_CREAT | os.O_CLOEXEC, 0o600)
    assert not os.get_inheritable(owner)
    fcntl.flock(owner, fcntl.LOCK_EX)
    assert not can_lock(path)
    begin_read, begin_write = os.pipe()
    ready_read, ready_write = os.pipe()
    finish_read, finish_write = os.pipe()
    for fd in (ready_write, finish_read):
        os.set_inheritable(fd, True)
    child = os.fork()
    if child == 0:
        try:
            os.close(begin_write)
            os.close(ready_read)
            os.close(finish_write)
            os.read(begin_read, 1)
            os.execv(sys.executable, (sys.executable, __file__, "--after-exec", str(ready_write), str(finish_read)))
        finally:
            os._exit(2)
    os.close(begin_read)
    os.close(ready_write)
    os.close(finish_read)
    try:
        if unlock:
            fcntl.flock(owner, fcntl.LOCK_UN)
        os.close(owner)
        while_fork_has_descriptor = can_lock(path)
        os.write(begin_write, b"x")
        assert select.select([ready_read], [], [], 5)[0] and os.read(ready_read, 1) == b"e"
        while_exec_child_lives = can_lock(path)
        assert while_fork_has_descriptor == unlock, (while_fork_has_descriptor, unlock)
        assert while_exec_child_lives
        return {"explicitUnlock": unlock, "descriptorCloseOnExec": True,
                "parentReacquiredBeforeChildExec": while_fork_has_descriptor,
                "parentReacquiredWithExecChildAlive": while_exec_child_lives}
    finally:
        os.close(begin_write)
        os.close(ready_read)
        os.close(finish_write)
        _, status = os.waitpid(child, 0)
        assert os.waitstatus_to_exitcode(status) == 0, status

with tempfile.TemporaryDirectory(prefix="lf-", dir=generated) as folder:
    lock = Path(folder) / "ledger.lock"
    print(json.dumps([run(lock, False), run(lock, True)]))
