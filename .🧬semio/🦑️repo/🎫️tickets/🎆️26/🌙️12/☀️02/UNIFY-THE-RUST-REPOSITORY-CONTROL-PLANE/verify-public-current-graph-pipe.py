"""🚰 Exercise the actual public current graph reader with an unread stdout pipe."""
import array
import fcntl
from hashlib import sha256
import json
import re
from pathlib import Path
import signal
import shutil
import subprocess
import sys
import tempfile
import termios
import time

binary, root, action = sys.argv[1:]
request = [binary, "--repo", root, "graph", "--graph-policy=current", "--tool=semio", "--json"]
with tempfile.TemporaryFile(dir=Path(root) / ".cache") as errors:
    with subprocess.Popen(request, cwd=root, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                          stderr=errors, bufsize=0, start_new_session=True) as child:
        try:
            deadline = time.monotonic() + 40
            queued = array.array("i", [0])
            while time.monotonic() < deadline and child.poll() is None:
                fcntl.ioctl(child.stdout, termios.FIONREAD, queued, True)
                if queued[0] >= 16384:
                    break
                time.sleep(.02)
            time.sleep(.2)
            if child.poll() is not None or queued[0] < 16384:
                errors.seek(0)
                raise ValueError(f"Expected blocked public stdout, observed {child.poll()}, {queued[0]}: {errors.read()[-4000:]!r}")
            free = shutil.disk_usage(Path.home()).free
            started = time.monotonic()
            if action == "interrupt":
                child.send_signal(signal.SIGINT)
                try:
                    status = child.wait(timeout=4)
                except subprocess.TimeoutExpired as failure:
                    errors.seek(0)
                    raise RuntimeError(f"Original blocked after SIGINT: {errors.read()[-8000:]!r}") from failure
                assert status == 130
                data = child.stdout.read()
                assert len(data) < 1 << 19
            elif action == "drain":
                try:
                    data, _ = child.communicate(timeout=20)
                except subprocess.TimeoutExpired as failure:
                    errors.seek(0)
                    received = failure.stdout or b""
                    try:
                        expanded = len(json.loads(received)["projects"]["p0"]["targets"]["build"]["inputs"])
                    except (ValueError, KeyError, TypeError):
                        expanded = None
                    raise RuntimeError(f"Original blocked after drain: {len(received)} bytes, {expanded} expanded inputs, {errors.read()[-8000:]!r}") from failure
                status = child.returncode
                assert status == 0
                observed = json.loads(data)["projects"]["p0"]["targets"]["build"]["inputs"]
                assert len(observed) == 6001 and observed[1].startswith("{workspaceRoot}/long/000000-")
                assert observed[-1].startswith("{workspaceRoot}/long/005999-")
            else:
                raise ValueError(action)
            errors.seek(0)
            output = errors.read()
            success = b"graph.native-current-whole.front-door"
            assert (success in output) == (action == "drain"), output[-4000:]
            run = re.search(rb"Run (\S+): output and log", output)
            assert run, output[-4000:]
            directory = Path(root) / ".cache/f/runs" / run[1].decode()
            result = json.loads((directory / "run.json").read_bytes())
            assert result["state"] == "finished" and result["exitCode"] == status, result
            retained = (directory / "output.log").read_bytes()
            assert retained.count(b"{workspaceRoot}/long/000000-") == 1
            if action == "drain":
                assert retained.count(b"{workspaceRoot}/long/005999-") == 1
            print(json.dumps({"action": action, "status": status, "queuedBytes": queued[0], "stdoutBytes": len(data),
                              "prefixSha256": sha256(data[:16384]).hexdigest(),
                              "hostFreeBytes": free, "collectorStarted": b"Starting collector" in output,
                              "elapsedMs": round((time.monotonic() - started) * 1000, 1)}))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
