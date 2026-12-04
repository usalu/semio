"""🧪 Exercise publication cancellation with an actual child and grandchild."""

import os
from pathlib import Path
import runpy
import signal
import subprocess
import sys
from tempfile import TemporaryDirectory
import time


TICKET = Path(__file__).resolve().parent
STAGE = TICKET / "run-history-reference-publication.py"
LEAF = """import os,pathlib,signal,sys,time
ready,terminal=map(pathlib.Path,sys.argv[1:])
def stop(signum,frame):
 terminal.write_text(str(os.getpid())); sys.exit(0)
signal.signal(signal.SIGTERM,stop)
ready.write_text(str(os.getpid()))
while True: time.sleep(0.1)
"""
DRIVER = """import pathlib,runpy,signal,subprocess,sys
stage=runpy.run_path(sys.argv[1]); signal.signal(signal.SIGTERM,stage['cancel'])
run=stage.get('run_stage',lambda command,**options: subprocess.run(command,check=True,**options))
try: run([sys.executable,'-c',sys.argv[2],*sys.argv[3:]])
except KeyboardInterrupt: sys.exit(29)
"""
ROOT = """import subprocess,sys
raise SystemExit(subprocess.call([sys.executable,'-c',*sys.argv[1:]]))
"""


def wait_for(path):
    until = time.monotonic() + 5
    while time.monotonic() < until:
        if path.is_file() and path.stat().st_size:
            return int(path.read_text())
        time.sleep(0.03)
    raise AssertionError(f"Missing process receipt {path.name}")


def test_publication_release(stage):
    class ReceiptWriter:
        def __init__(self, path, cancelled=False):
            self.path = path
            self.cancelled = cancelled
            self.polls = 0

        def wait(self, _seconds):
            self.polls += 1
            if self.cancelled:
                return True
            if self.polls == 1:
                self.path.write_text("grouped-firefox status=1")
            elif self.polls == 2:
                self.path.write_text("grouped-firefox status=1\n")
            else:
                raise AssertionError("Terminal receipt did not release publication")
            return False

    with TemporaryDirectory(prefix="process-release-", dir=TICKET / "🗑️generated") as scratch:
        first, second = (Path(scratch) / name for name in ("first", "second"))
        first.write_text("complete status=0\n")
        write = ReceiptWriter(second)
        wait = stage["wait_for_publication_release"]
        assert wait((first, second), write)
        assert write.polls == 2
        second.unlink()
        cancel = ReceiptWriter(second, cancelled=True)
        assert not wait((first, second), cancel)
        assert cancel.polls == 1


def test_long_predecessor_deadline(stage):
    wait = stage["wait_for_publication_release"]
    globals_ = wait.__globals__
    clock = [0]
    class Clock:
        @staticmethod
        def monotonic(): return clock[0]
    class Simulated:
        def __init__(self, path, terminal_at=None): self.path, self.terminal_at = path, terminal_at
        def wait(self, seconds):
            clock[0] += seconds
            if self.terminal_at is not None and clock[0] >= self.terminal_at:
                self.path.write_text("complete status=0\n")
            return False
    original = globals_["time"]
    with TemporaryDirectory(prefix="process-deadline-", dir=TICKET / "🗑️generated") as scratch:
        path = Path(scratch) / "predecessor.status"
        try:
            globals_["time"] = Clock
            assert wait([path], Simulated(path, 172805))
            assert clock[0] >= 172805
            clock[0] = 0
            path.write_text("complete status=0")
            try: wait([path], Simulated(path))
            except TimeoutError: pass
            else: raise AssertionError("Malformed receipt did not time out")
            assert clock[0] >= 176400
        finally: globals_["time"] = original


def test_publication_deadline_arguments_and_failure(stage):
    parse = stage["controller_arguments"]
    assert parse(["old", "other", "new"]).publication_wait_seconds == 176400
    assert parse(["old", "other", "new", "--publication-wait-seconds", "300"]).publication_wait_seconds == 300
    for invalid in ("0", "-1", "abc"):
        try: parse(["old", "other", "new", "--publication-wait-seconds", invalid])
        except SystemExit as error: assert error.code == 2
        else: raise AssertionError("Invalid handoff timeout accepted")
    release = stage["release_publication"]
    globals_ = release.__globals__
    original = globals_["wait_for_publication_release"]
    with TemporaryDirectory(prefix="process-release-failure-", dir=TICKET / "🗑️generated") as scratch:
        marker = Path(scratch) / "permission.status"
        errors = []
        try:
            def fail(*_args): raise TimeoutError("terminal missing")
            globals_["wait_for_publication_release"] = fail
            release([], marker, object(), 300, errors.append)
            assert len(errors) == 1 and isinstance(errors[0], TimeoutError) and not marker.exists()
        finally: globals_["wait_for_publication_release"] = original
        terminal = Path(scratch) / "predecessor.status"
        terminal.write_text("done status=1\n")
        class Cancellation:
            def wait(self, _seconds): return True
        release([terminal], marker, Cancellation(), 300, errors.append)
        assert marker.read_text() == "preview stopped\n"
        marker.unlink(); terminal.unlink()
        release([terminal], marker, Cancellation(), 300, errors.append)
        assert not marker.exists() and len(errors) == 1


def main():
    stage = runpy.run_path(str(STAGE))
    test_publication_release(stage)
    test_long_predecessor_deadline(stage)
    test_publication_deadline_arguments_and_failure(stage)
    if "run_stage" in stage:
        stage["run_stage"]([sys.executable, "-c", "raise SystemExit(0)"])
        try:
            stage["run_stage"]([sys.executable, "-c", "raise SystemExit(7)"])
        except subprocess.CalledProcessError as error:
            assert error.returncode == 7
        else:
            raise AssertionError("Stage hid the child failure")
    if os.name == "nt":
        return
    with TemporaryDirectory(prefix="process-cancel-", dir=TICKET / "🗑️generated") as scratch:
        ready, terminal = (Path(scratch) / name for name in ("ready", "terminal"))
        command = [sys.executable, "-c", DRIVER, str(STAGE), ROOT, LEAF, str(ready), str(terminal)]
        with subprocess.Popen(command, start_new_session=True) as owner:
            leaf = wait_for(ready)
            try:
                owner.terminate()
                assert owner.wait(timeout=12) == 29
                assert wait_for(terminal) == leaf
            finally:
                if not terminal.exists():
                    try:
                        os.kill(leaf, signal.SIGTERM)
                        wait_for(terminal)
                    except ProcessLookupError:
                        pass
    with TemporaryDirectory(prefix="process-source-cancel-", dir=TICKET / "🗑️generated") as scratch:
        source, ready, terminal = (Path(scratch) / name for name in ("source", "ready", "terminal"))
        with subprocess.Popen([sys.executable, "-c", LEAF, str(ready), str(terminal)]) as holder:
            try:
                assert wait_for(ready) == holder.pid
                started = time.monotonic()
                stage["release_source"](source, holder)
                assert time.monotonic() - started < 5
                assert holder.returncode == 0
                assert source.with_suffix(".STOP").is_file()
                assert wait_for(terminal) == holder.pid
            finally:
                if holder.poll() is None:
                    holder.kill()
    print("Stage exit codes, descendant cancellation and queued source release passed")


if __name__ == "__main__":
    main()
