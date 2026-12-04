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


def main():
    stage = runpy.run_path(str(STAGE))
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
