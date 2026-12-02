"""🚦️ Compare guarded subprocess completion against Python's terminal wait."""
import os
import signal
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import time
from pathlib import Path


WAITER = Path(__file__).with_name("wait-for-command.ts")
BUN = sys.argv[1]


def suspended_exit(code, guarded):
    wrapper = [BUN, WAITER] if guarded else []
    if os.name != "posix":
        return subprocess.run([*wrapper, sys.executable, "-c", f"raise SystemExit({code})"], timeout=10).returncode
    script = f"import os,signal; print(os.getpid(),flush=True); os.kill(os.getpid(),signal.SIGSTOP); raise SystemExit({code})"
    argv = [*wrapper, sys.executable, "-c", script]
    with subprocess.Popen(argv, stdout=subprocess.PIPE, text=True) as command:
        child = int(command.stdout.readline())
        time.sleep(0.15)
        try:
            assert command.poll() is None
        finally:
            os.kill(child, signal.SIGCONT)
        return command.wait(timeout=10)


def terminal_status_after_supervisor_suspension():
    generated = WAITER.parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=generated) as scratch:
        receipt = Path(scratch) / "terminal.status"
        env = dict(os.environ, SEMIO_GUARDED_COMMAND_STATUS_FILE=str(receipt))
        command = [BUN, WAITER, sys.executable, "-c", "import time; time.sleep(0.5); raise SystemExit(7)"]
        with subprocess.Popen(command, env=env) as waiter:
            time.sleep(0.1)
            os.kill(waiter.pid, signal.SIGSTOP)
            try:
                time.sleep(0.15)
                assert not receipt.exists()
            finally:
                os.kill(waiter.pid, signal.SIGCONT)
            assert waiter.wait(timeout=10) == 7
            assert receipt.read_text().strip() == "7"


def terminal_status_through_zsh():
    zsh = shutil.which("zsh")
    if zsh is None:
        return
    with TemporaryDirectory(dir=WAITER.parent / "🗑️generated") as scratch:
        receipt = Path(scratch) / "terminal.status"
        env = dict(os.environ, SEMIO_GUARDED_COMMAND_STATUS_FILE=str(receipt))
        script = """
        source "$1"
        shift
        "$@" &
        child=$!
        print -r -- "$child"
        wait_for_terminal "$child" "$SEMIO_GUARDED_COMMAND_STATUS_FILE"
        """
        command = [zsh, "-c", script, "launcher", WAITER.with_name("wait-for-terminal.zsh"), BUN, WAITER, sys.executable, "-c", "import time; time.sleep(0.5); raise SystemExit(7)"]
        with subprocess.Popen(command, env=env, stdout=subprocess.PIPE, text=True) as launcher:
            child = int(launcher.stdout.readline())
            time.sleep(0.1)
            os.kill(child, signal.SIGSTOP)
            try:
                time.sleep(0.15)
                assert launcher.poll() is None
            finally:
                os.kill(child, signal.SIGCONT)
            assert launcher.wait(timeout=10) == 7


for status in (0, 7, 127, 145):
    assert suspended_exit(status, True) == suspended_exit(status, False) == status

if os.name == "posix":
    forwarding = [BUN, WAITER, sys.executable, "-u", "-c",
                  "import signal,sys; signal.signal(signal.SIGTERM, lambda *_: sys.exit(23)); print('ready'); signal.pause()"]
    with subprocess.Popen(forwarding, stdout=subprocess.PIPE, text=True) as command:
        assert command.stdout.readline().strip() == "ready"
        command.terminate()
        assert command.wait(timeout=10) == 23
    terminal_status_after_supervisor_suspension()
    terminal_status_through_zsh()
    print("Child and supervisor suspension cases and signal forwarding passed")
else:
    print("Four terminal exit cases passed")
