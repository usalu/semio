"""🚰 Check genuine current-catalogue cancellation with a saturated stderr pipe."""
import json
import os
from pathlib import Path
import re
import select
import signal
import subprocess
import sys
import time


binary, root, queue, ready = sys.argv[1:]
queue, ready = Path(queue), Path(ready)
contract = json.loads(Path(__file__).with_name("public-catalogue-stderr.json").read_bytes())
interrupt = contract["interrupt"]
timeout = interrupt["maximumMilliseconds"] / 1000
command = [binary, "--repo", root, *contract["arguments"]]
message = re.compile(rb"Run (\S+): output and log")
read_end, write_end = os.pipe()


def queued(pid):
    try:
        for path in queue.iterdir():
            try:
                marker = json.loads(path.read_bytes())
            except (OSError, ValueError):
                continue
            if marker.get("pid") == pid and marker.get("mode") == "shared":
                return True
    except FileNotFoundError:
        pass
    return False


def drain(descriptor):
    result = bytearray()
    while select.select([descriptor], [], [], 0)[0]:
        chunk = os.read(descriptor, 8192)
        if not chunk:
            break
        result.extend(chunk)
    return bytes(result)


try:
    with subprocess.Popen(command, cwd=root, env=dict(os.environ, SEMIO_REPO_PROFILE="0"),
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=write_end) as child:
        try:
            line = bytearray()
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                line.extend(drain(read_end))
                if message.search(line) and queued(child.pid):
                    break
                time.sleep(0.02)
            run = message.search(line)
            assert run and queued(child.pid), (child.poll(), bytes(line))
            os.set_blocking(write_end, False)
            filled = 0
            try:
                for size in (4096, 1):
                    while True:
                        try:
                            filled += os.write(write_end, b"\0" * size)
                        except BlockingIOError:
                            break
            finally:
                os.set_blocking(write_end, True)
            assert filled >= contract["minimumPipeBytes"]
            ready.write_text(str(child.pid))
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and queued(child.pid):
                time.sleep(0.02)
            assert not queued(child.pid), "Image reader never left its verified queue"
            time.sleep(2)
            assert not select.select([child.stdout], [], [], 0)[0], "Expected the diagnostic to block stdout"
            started = time.monotonic()
            child.send_signal(getattr(signal, interrupt["signal"]))
            try:
                status = child.wait(timeout=timeout)
            except subprocess.TimeoutExpired as problem:
                delivered = drain(read_end)
                child.wait(timeout=timeout)
                delivered += drain(read_end)
                assert contract["initialNotice"].encode() in delivered and child.returncode == interrupt["exitCode"], (
                    child.returncode, delivered.lstrip(b"\0")[:512])
                raise RuntimeError("The current-generation notice held the interrupted native command until stderr was drained") from problem
            elapsed = (time.monotonic() - started) * 1000
            assert status == interrupt["exitCode"]
            stdout = child.stdout.read()
            assert len(stdout) == interrupt["stdoutBytes"]
            assert not queued(child.pid)
            record = Path(root) / ".cache/f/runs" / run[1].decode() / "run.json"
            verdict = json.loads(record.read_bytes())
            assert verdict["state"] == "finished" and verdict["exitCode"] == status
            print(json.dumps({"command": "show projects", "pipeBytes": filled,
                              "exit": status, "elapsedMs": round(elapsed, 2), "stdoutBytes": len(stdout), "run": verdict["id"]}))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
finally:
    os.close(read_end)
    os.close(write_end)
