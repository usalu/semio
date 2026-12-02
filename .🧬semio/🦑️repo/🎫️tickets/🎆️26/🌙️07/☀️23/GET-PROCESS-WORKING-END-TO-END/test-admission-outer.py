"""🧪 Exercise capacity-outer status and signal handling with a mock admission process."""
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
mock = generated / "mock-capacity-outer.py"
mock.write_text('''import os, signal, subprocess, sys
from pathlib import Path
mode, marker, *command = sys.argv[1:]
if mode == "refuse": sys.exit(73)
assert "SEMIO_ADMISSION_STATUS_FILE" not in os.environ
child = subprocess.Popen(command, env=os.environ | {"SEMIO_TEST_GRANT": "admitted"})
Path(marker).write_text(str(os.getpid()) + \" \" + str(os.getppid()))
def forward(sig, _): child.send_signal(sig)
signal.signal(signal.SIGTERM, forward)
signal.signal(signal.SIGINT, forward)
result = child.wait()
sys.exit(91 if mode == "outer-failure" else result if result >= 0 else 128-result)
''')
launch = 'source "$1"; receipt=$2; shift 2; "$@" & pid=$!; wait_for_terminal "$pid" "$receipt"'
marker = generated / "admission-outer-test.pid"
outer = generated / "admission-outer-parent.status"


def run(mode, code, terminate=None):
    marker.unlink(missing_ok=True)
    outer.unlink(missing_ok=True)
    env = os.environ | {"SEMIO_ADMISSION_STATUS_FILE": str(outer)}
    child = [sys.executable, "-c", f"import os; assert os.environ['SEMIO_TEST_GRANT']=='admitted'; raise SystemExit({code})"]
    if terminate:
        ready = generated / "admission-outer-child.ready"
        ready.unlink(missing_ok=True)
        child = [sys.executable, "-c", f"import signal,sys; from pathlib import Path; signal.signal(signal.SIGTERM, lambda *_: sys.exit(23)); signal.signal(signal.SIGINT, lambda *_: sys.exit(23)); Path({str(ready)!r}).touch(); signal.pause()"]
    cmd = ["/bin/zsh", "-c", launch, "test", str(ticket / "wait-for-terminal.zsh"), str(outer), sys.executable, str(ticket / "guard-admitted-command.py"), sys.executable, str(mock), mode, str(marker), *child]
    with subprocess.Popen(cmd, env=env) as process:
        if terminate:
            deadline = time.monotonic() + 10
            while not (marker.exists() and ready.exists()) and time.monotonic() < deadline:
                time.sleep(0.02)
            assert marker.exists() and ready.exists()
            os.kill(int(marker.read_text().split()[1]), terminate)
        return process.wait(timeout=10)


assert run("accept", 0) == 0 and outer.read_text().strip() == "0"
assert run("accept", 7) == 7 and outer.read_text().strip() == "7"
assert run("refuse", 0) == 73 and outer.read_text().strip() == "73" and not marker.exists()
assert run("outer-failure", 0) == 91 and outer.read_text().strip() == "91"
for sig in (signal.SIGTERM, signal.SIGINT):
    assert run("accept", 0, terminate=sig) == 23 and outer.read_text().strip() == "23"
for suspended_index in (0, 1):
    marker.unlink(missing_ok=True)
    outer.unlink(missing_ok=True)
    env = os.environ | {"SEMIO_ADMISSION_STATUS_FILE": str(outer)}
    child = [sys.executable, "-c", "import time; time.sleep(0.5); raise SystemExit(7)"]
    cmd = ["/bin/zsh", "-c", launch, "test", str(ticket / "wait-for-terminal.zsh"), str(outer), sys.executable, str(ticket / "guard-admitted-command.py"), sys.executable, str(mock), "accept", str(marker), *child]
    with subprocess.Popen(cmd, env=env) as process:
        deadline = time.monotonic() + 10
        while not marker.exists() and time.monotonic() < deadline: time.sleep(0.02)
        assert marker.exists()
        suspended = int(marker.read_text().split()[suspended_index])
        os.kill(suspended, signal.SIGSTOP)
        try:
            time.sleep(0.8)
            assert not outer.exists() and process.poll() is None
        finally:
            os.kill(suspended, signal.SIGCONT)
        assert process.wait(timeout=10) == 7
print("admitted success/failure, refusal-before-spawn, grant propagation, outer failure, signal forwarding and suspension passed")
