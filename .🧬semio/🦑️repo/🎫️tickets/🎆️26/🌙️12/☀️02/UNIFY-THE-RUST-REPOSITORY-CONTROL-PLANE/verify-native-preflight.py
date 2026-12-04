"""🩺️ Exercises the worker and the ordinary issued preflight on an existing checkout."""

import ctypes
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


binary, root, scratch, *paths = sys.argv[1:]
root = Path(root).resolve()
binary = str(Path(binary).resolve())
env = dict(os.environ, SEMIO_LANGUAGE="en")
for key in ("SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TICKET_FOLDER", "SEMIO_NATIVE_PREFLIGHT_READER", "SEMIO_NATIVE_PREFLIGHT_LAWS_READER",
            "SEMIO_SCRIPT_PROCESS_INVOCATION", "NX_INVOCATION_ROOT_PID", "SEMIO_BUILD_INVOCATION_PATH"):
    env.pop(key, None)


def run(arguments, data=None, environment=env, timeout=180):
    begin = time.monotonic()
    reply = subprocess.run([binary, *arguments], cwd=root, env=environment, input=data,
                           capture_output=True, text=True, timeout=timeout)
    return reply, round((time.monotonic() - begin) * 1000, 1)


def observe(phase, value):
    reply, elapsed = run(["--read-preflight"], json.dumps(dict(version=1, phase=phase, input=value)))
    assert reply.returncode == 0 and not reply.stderr, (reply.returncode, reply.stderr)
    frame = json.loads(reply.stdout)
    assert frame.keys() == {"version", "phase", "result"} and frame["phase"] == phase
    return frame["result"], elapsed


def independent_available(directory):
    if os.name == 'nt':
        value = ctypes.c_uint64()
        native = ctypes.windll.kernel32.GetDiskFreeSpaceExW
        native.argtypes = [ctypes.c_wchar_p, ctypes.POINTER(ctypes.c_uint64), ctypes.c_void_p, ctypes.c_void_p]
        assert native(str(directory), ctypes.byref(value), None, None)
        return value.value
    data = os.statvfs(directory)
    return data.f_bavail * (data.f_frsize or data.f_bsize)


with tempfile.TemporaryDirectory(prefix="preflight-", dir=scratch) as area:
    cache = Path(area) / "unallocated"
    space, wall = observe("space", str(cache))
    independent = independent_available(cache.parent)
    assert abs(space - independent) < 64 * 1024 * 1024, (space, independent)
    assert not cache.exists(), cache
    print(json.dumps(dict(kind="space", bytes=space, independentBytes=independent, elapsedMs=wall)), flush=True)
    if os.name != 'nt':
        physical, wall = observe("physical", str(cache))
        assert physical["facts"]["tools"] == [] and not cache.exists()
        if sys.platform == "linux":
            assert physical["facts"]["exchange"] == "supported"
        else:
            assert physical["facts"]["exchange"] == "unprobed"
        missing, _ = observe("evaluate", physical["facts"])
        assert any("missing executable:" in item["en"] and "Programm fehlt:" in item["de"] for item in missing)
        print(json.dumps(dict(kind="physical", facts=physical["facts"], elapsedMs=wall)), flush=True)

bad, _ = run(["--read-preflight"], '{"version":1,"phase":"space","input":".","scope":true}')
assert bad.returncode != 0 and bad.stdout == ""
help_output, _ = run(["preflight", "--help"])
assert help_output.returncode == 0 and "preflight" in help_output.stdout
for language, message in [("en", "Expected repo preflight"), ("de", "Erwartet wird repo preflight")]:
    refused, wall = run([f"--lang={language}", "preflight", "--scope=worker"])
    assert refused.returncode == 2 and message in refused.stderr, (refused.returncode, refused.stderr)
    assert "door.capacity" not in refused.stderr and "preflight:physical" not in refused.stderr
    print(json.dumps(dict(kind="invalid", language=language, elapsedMs=wall)), flush=True)
for language, extra in [("en", []), ("de", paths)]:
    report, elapsed = run([f"--lang={language}", "preflight", *extra], environment=dict(env, SEMIO_LANGUAGE=language), timeout=1800)
    combined = report.stdout + report.stderr
    print(json.dumps(dict(kind="public", language=language, arguments=extra, elapsedMs=elapsed,
                          exit=report.returncode, stdout=report.stdout[-8000:], stderr=report.stderr[-12500:])), flush=True)
    assert "preflight:physical" in combined or "preflight:space" in combined, combined
    if os.environ.get("SEMIO_EXPECT_NATIVE_PREFLIGHT_LAWS") == "1":
        for phase in ("cycles", "outputs", "preparation"):
            assert f'"command":"preflight:{phase}"' in combined, combined
    assert report.returncode == 0, combined
