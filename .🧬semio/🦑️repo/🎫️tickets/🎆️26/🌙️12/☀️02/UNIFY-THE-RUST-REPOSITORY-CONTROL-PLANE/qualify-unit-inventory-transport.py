"""📥 Verify two finite worker protocols over real operating-system pipes."""
from array import array
from concurrent.futures import ThreadPoolExecutor
import fcntl
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import termios
import time

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
leases = "leases" in sys.argv[2:]
pattern = "🧰*/🔨*/🏃*process/🔒*leases/📋*status/📡*worker" if leases else "🧰*/🛍*/🦑*/🔨*/📚*/🏗*/🧩*units/📁*inventory"
module = next(repo.glob(pattern))
port = json.loads((module / "🔣️.json").read_bytes())["definitions"]["Worker"]["const"]
rows = json.loads((module / "🧪️tests/input-transport.json").read_bytes())
request = dict(version=1, directories=[], atMs=0, violations=0) if leases else dict(version=1, language="go")
expected_output = dict(version=1, reports=[]) if leases else dict(version=1, files=[])
prefix = json.dumps(request).ljust(port["maximumRequestBytes"])
rows.extend([dict(case="maximum", prefix=prefix, expected=0),
             dict(case="oversized", prefix=prefix+"x", expected=75 if leases else 2)])


def observe(row):
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb", buffering=0) as source, os.fdopen(write_fd, "wb", buffering=0) as writer:
        with subprocess.Popen([sys.argv[1], port["argument"]], stdin=source, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, cwd=directory) as process:
            try:
                writer.write(row["prefix"].encode())
                if row["case"] == "cancel":
                    pending = array("i", [0])
                    end = time.monotonic() + 5
                    while True:
                        fcntl.ioctl(source, termios.FIONREAD, pending, True)
                        if pending[0] == 0:
                            break
                        if time.monotonic() >= end or process.poll() is not None:
                            raise RuntimeError("Worker did not consume the request prefix")
                        time.sleep(.005)
                    process.send_signal(signal.SIGINT)
                if row["case"] not in ("unfinished", "cancel"):
                    writer.close()
                try:
                    status = process.wait(timeout=port["maximumInputMilliseconds"] / 1000 + 2)
                except subprocess.TimeoutExpired:
                    status = "timeout"
                    process.kill()
                    process.wait()
                result = process.stdout.read()
                correct = json.loads(result) == expected_output if status == 0 and row["expected"] == 0 else not result
                return dict(case=row["case"], expected=row["expected"], status=status, stdout=len(result), outputCorrect=correct)
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()


def output_started(pid):
    import ctypes
    api = ctypes.CDLL("/usr/lib/libproc.dylib").proc_pidinfo
    api.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_ulonglong, ctypes.c_void_p, ctypes.c_int]
    threads = (ctypes.c_uint64 * 64)()
    count = api(pid, 6, 0, threads, ctypes.sizeof(threads))
    for thread in threads[:count // 8]:
        info = ctypes.create_string_buffer(112)
        if api(pid, 5, thread, info, len(info)) == len(info) and b"repo-worker-output" in info.raw[48:]:
            return True
    return False


def blocked_output():
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb", buffering=0) as reader, os.fdopen(write_fd, "wb", buffering=0) as writer:
        os.set_blocking(writer.fileno(), False)
        filled = 0
        while True:
            try:
                filled += writer.write(b"!" * 4096) or 0
                remaining = writer.write(b"!")
                if remaining is None:
                    break
                filled += remaining
            except BlockingIOError:
                break
        os.set_blocking(writer.fileno(), True)
        with subprocess.Popen([sys.argv[1], port["argument"]], stdin=subprocess.PIPE, stdout=writer,
                              stderr=subprocess.PIPE, cwd=directory) as process:
            try:
                process.stdin.write(json.dumps(request).encode())
                process.stdin.close()
                deadline = time.monotonic() + 5
                while time.monotonic() < deadline:
                    if output_started(process.pid):
                        break
                    time.sleep(.025)
                else:
                    raise RuntimeError("Could not observe the blocked output thread")
                process.send_signal(signal.SIGINT)
                status = process.wait(timeout=2)
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
        writer.close()
        observed = reader.read()
        return dict(case="blockedOutput", expected=130, status=status, stdout=len(observed)-filled,
                    outputCorrect=observed == b"!" * filled)


with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated/art") as directory, ThreadPoolExecutor(max_workers=5) as pool:
    results = list(pool.map(observe, rows))
    if sys.platform == "darwin" and "--blocked-output" in sys.argv:
        results.append(blocked_output())
print(json.dumps(results), flush=True)
sys.exit(any(row["expected"] != row["status"] or not row["outputCorrect"] for row in results))
