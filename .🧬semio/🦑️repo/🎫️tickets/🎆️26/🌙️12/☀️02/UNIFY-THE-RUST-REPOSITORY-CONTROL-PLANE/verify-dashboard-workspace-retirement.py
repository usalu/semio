"""🌀 Verify detached dashboard process retirement and successor namespace custody."""

import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import shutil
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import time

binary, parent = (Path(value).resolve(strict=True) for value in sys.argv[1:3])
endpoint_only = sys.argv[3:] == ["endpoint"]
fixture = json.loads(Path(__file__).with_name("dashboard-daemon-workspace-cases.json").read_text())
assert sys.platform != "win32", "Physical rename journeys require Unix workspace semantics"
pid_file = ".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/daemon.pid"


def wait_until(predicate, seconds):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        try:
            if value := predicate():
                return value
        except FileNotFoundError:
            pass
        time.sleep(0.02)
    return None


def start(root, runtime):
    env = dict(os.environ, SEMIO_DASHBOARD_INSTANCE="", SEMIO_DASHBOARD_RUNTIME_DIR=str(runtime), SEMIO_LANGUAGE="en")
    return subprocess.Popen([binary, "daemon", "serve", "--root", root],
                            cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, start_new_session=True)


def ready(root, child):
    def get():
        marker = root / pid_file
        endpoint = marker.with_name("daemon.endpoint")
        if marker.read_text().strip() != str(child.pid):
            return None
        recorded = endpoint.read_text().strip()
        socket = Path(json.loads(recorded)["endpoint"] if recorded.startswith("{") else recorded)
        return (marker, endpoint, socket) if socket.exists() else None
    value = wait_until(get, 5)
    if value is None:
        details = child.communicate(timeout=1)[1].decode(errors="replace") if child.poll() is not None else ""
        raise AssertionError(f"daemon {child.pid} did not become ready, status {child.poll()}: {details}")
    return value


def control(peer, message):
    payload = b"\x01" + json.dumps(message).encode()
    peer.sendall(struct.pack("<I", len(payload)) + payload)


def frames(peer, streams, output):
    try:
        block = peer.recv(65536)
    except socket.timeout:
        return []
    if not block:
        return []
    streams.extend(block)
    messages = []
    while len(streams) >= 5:
        size, kind = struct.unpack_from("<IB", streams)
        if len(streams) < size + 4:
            break
        data = bytes(streams[5:size+4])
        del streams[:size+4]
        if kind == 1:
            messages.append(json.loads(data))
        elif kind == 2:
            name_size = int.from_bytes(data[:2], "little")
            if data[2:2+name_size] == b"owned":
                output.extend(data[2+name_size:])
    return messages


def start_task(peer, root, streams, output):
    peer.settimeout(0.1)
    attached = wait_until(lambda: frames(peer, streams, output), 3)
    assert attached and attached[0]["type"] == "attached", attached
    protocol = attached[0]["protocol"]
    control(peer, dict(type="hello", client_id="headless", protocol=protocol, build_id=attached[0]["build_id"]))
    control(peer, dict(type="watch"))
    control(peer, dict(type="attach", client_id="headless"))
    child_script = (
        "import os, signal, sys, time; "
        "signal.signal(signal.SIGINT, lambda *_: (print('child retired by INT', flush=True), sys.exit(0))); "
        "print('child ready', os.getpid(), flush=True); time.sleep(20)"
    )
    command = dict(cmd=sys.executable, args=["-u", "-c", child_script], cwd=str(root), env=[], cols=100, rows=30)
    control(peer, dict(type="spawn", session_id="owned", command=command))
    def ready_task():
        messages = frames(peer, streams, output)
        errors = [item for item in messages if item["type"] == "error"]
        assert not errors, errors
        for line in output.splitlines():
            if line.startswith(b"child ready "):
                return int(line.split()[-1])
        return None
    task = wait_until(ready_task, 5)
    assert task, bytes(output)
    return task


def drain_task(peer, streams, output, old, target, pid):
    observed = set()
    def stopped():
        for item in frames(peer, streams, output):
            if item["type"] == "session_changed" and item["session"]["session_id"] == "owned":
                observed.add(item["session"]["status"])
            if item["type"] == "shutdown":
                observed.add("shutdown")
        return old.poll() is not None and {"exited", "shutdown"} <= observed
    retired = wait_until(stopped, 6) is not None
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        reaped = True
    else:
        reaped = False
    return {"retired":retired,"childReaped":reaped,"finalOutput":target.encode() in output,
            "stages":sorted(observed)}



def finish(child):
    if child.poll() is not None:
        child.communicate()
        return
    child.send_signal(signal.SIGCONT)
    child.send_signal(signal.SIGINT)
    try:
        child.communicate(timeout=6)
    except subprocess.TimeoutExpired:
        child.kill()
        child.communicate(timeout=3)


def contains_pid(root, runtime, language, pid):
    env = dict(os.environ, SEMIO_DASHBOARD_INSTANCE="", SEMIO_DASHBOARD_RUNTIME_DIR=str(runtime), SEMIO_LANGUAGE=language)
    result = subprocess.run([binary, "daemon", "status", "--root", root], cwd=root, env=env,
                            capture_output=True, text=True, timeout=5)
    assert result.returncode == 0, (result.stderr, result.returncode)
    return bool(re.search(rf"(?<!\d){pid}(?!\d)", result.stdout))


def endpoint_custody():
    passed = True
    for case in fixture["endpointCustody"]:
        children = []
        with tempfile.TemporaryDirectory(prefix="dw-", dir=parent) as work:
            base = Path(work)
            root, moved, runtime = base / "r", base / "m", base / "s"
            root.mkdir()
            runtime.mkdir()
            old = start(root, runtime); children.append(old)
            try:
                _, _, sock = ready(root, old)
                old.send_signal(signal.SIGSTOP)
                root.rename(moved)
                root.mkdir()
                sock.unlink()
                sock.with_suffix(".lock").unlink()
                successor = start(root, runtime); children.append(successor)
                ready(root, successor)
                for language in case["languages"]:
                    found_successor = contains_pid(root, runtime, language, successor.pid)
                    wrong_successor = contains_pid(moved, runtime, language, successor.pid)
                    result = found_successor and not wrong_successor
                    print(json.dumps({"case":case["name"],"language":language,"successorReady":found_successor,
                                      "movedConnectedToSuccessor":wrong_successor,"passed":result}),flush=True)
                    passed &= result
                if passed:
                    finish(old)
                    relocated = start(moved, runtime); children.append(relocated)
                    ready(moved, relocated)
                    for language in case["languages"]:
                        own_endpoint = contains_pid(moved, runtime, language, relocated.pid)
                        successor_endpoint = contains_pid(root, runtime, language, successor.pid)
                        result = own_endpoint and successor_endpoint
                        print(json.dumps({"case":"relocated checkout can start its own daemon","language":language,
                                          "ownEndpoint":own_endpoint,"successorEndpoint":successor_endpoint,"passed":result}),flush=True)
                        passed &= result
            finally:
                for child in reversed(children):
                    finish(child)
    return passed


for case in fixture["observations"]:
    offset = 0
    retired_at = None
    for value, repeated in itertools.groupby(case["steps"]):
        count = len(list(repeated))
        if value == "replaced":
            retired_at = offset
            break
        if value == "missing" and count >= fixture["policy"]["missingObservations"]:
            retired_at = offset + fixture["policy"]["missingObservations"] - 1
            break
        offset += count
    assert retired_at == case["retiredAt"], (case["name"], retired_at)

if endpoint_only:
    sys.exit(0 if endpoint_custody() else 1)

failed = False
for case in fixture["headless"]:
    children = []
    with tempfile.TemporaryDirectory(prefix="dw-", dir=parent) as work:
        base = Path(work)
        root, runtime = base / "r", base / "s"
        if case["workspace"] == "inaccessible":
            root = base / "a" / "r"
        root.mkdir(parents=True)
        runtime.mkdir()
        old = start(root, runtime); children.append(old)
        try:
            old_pid, old_endpoint, old_socket = ready(root, old)
            before = root.stat()
            started = time.monotonic()
            if case["workspace"] == "same":
                old.send_signal(signal.SIGINT)
                retired = wait_until(lambda: old.poll() is not None, 2.5) is not None
                removed = all(not path.exists() for path in (old_pid, old_endpoint, old_socket, old_socket.with_suffix(".lock")))
                result = {"case":case["name"],"retired":retired,"ownedMarkersRemoved":removed}
                passed = retired == case["retired"] and removed and old.returncode == 0
            elif case["workspace"] == "missing":
                details = {}
                if case.get("liveTask"):
                    with socket.socket(socket.AF_UNIX) as peer:
                        peer.connect(str(old_socket))
                        streams, output = bytearray(), bytearray()
                        task = start_task(peer, root, streams, output)
                        shutil.rmtree(root)
                        started = time.monotonic()
                        details = drain_task(peer, streams, output, old, case["finalOutput"], task)
                    retired = details["retired"]
                else:
                    shutil.rmtree(root)
                    retired = wait_until(lambda: old.poll() is not None, 2.5) is not None
                result = {"case":case["name"],**details,"retired":retired,"socketSurvived":old_socket.exists(),"elapsedMs":round(1000*(time.monotonic()-started))}
                passed = retired == case["retired"] and (not retired or old.returncode == 0 and not old_socket.exists())
                if details:
                    passed &= details["childReaped"] and details["finalOutput"]
                passed &= not root.exists()
            elif case["workspace"] == "inaccessible":
                anchor = root.parent
                mode = anchor.stat().st_mode & 0o777
                anchor.chmod(0)
                inaccessible = False
                try:
                    try:
                        root.stat()
                    except PermissionError:
                        inaccessible = True
                    time.sleep(1.25)
                    alive = old.poll() is None and old_socket.exists()
                finally:
                    anchor.chmod(mode)
                shutil.rmtree(root)
                retired = wait_until(lambda: old.poll() is not None, 2.5) is not None
                result = {"case":case["name"],"physicallyInaccessible":inaccessible,
                          "aliveWhileInaccessible":alive,"retiredAfterDeletion":retired}
                passed = inaccessible and alive and retired == case["retired"] and (not retired or old.returncode == 0)
            elif "successorMarkers" not in case:
                root.rename(base / "old")
                root.mkdir()
                sentinel = root / "proof"
                sentinel.write_text("successor data")
                retired = wait_until(lambda: old.poll() is not None, 2.5) is not None
                intact = sentinel.read_text() == "successor data" and sorted(root.iterdir()) == [sentinel]
                result = {"case":case["name"],"retired":retired,"replacementIntact":intact,"socketSurvived":old_socket.exists(),
                          "elapsedMs":round(1000*(time.monotonic()-started))}
                passed = retired == case["retired"] and intact and (not retired or old.returncode == 0 and not old_socket.exists())
            else:
                old.send_signal(signal.SIGSTOP)
                root.rename(base / "old")
                root.mkdir()
                after = root.stat()
                assert (after.st_dev, after.st_ino) != (before.st_dev, before.st_ino)
                old_socket.unlink()
                old_socket.with_suffix(".lock").unlink()
                successor = start(root, runtime); children.append(successor)
                marker, endpoint, socket = ready(root, successor)
                files = [marker, endpoint, socket, socket.with_suffix(".lock")]
                owned = [(file.lstat().st_dev, file.lstat().st_ino) for file in files]
                old.send_signal(signal.SIGCONT)
                old.send_signal(signal.SIGINT)
                retired = wait_until(lambda: old.poll() is not None, 4) is not None
                intact = all(file.exists() and (file.lstat().st_dev, file.lstat().st_ino)==identity
                             for file, identity in zip(files, owned))
                alive = successor.poll() is None
                result = {"case":case["name"],"retired":retired,"successorMarkers":intact,"successorAlive":alive}
                passed = retired == case["retired"] and intact == case["successorMarkers"] and alive and old.returncode == 0
            print(json.dumps({**result,"passed":passed}),flush=True)
            failed |= not passed
        finally:
            for child in reversed(children):
                finish(child)
print(json.dumps({"binary":str(binary),"sha256":hashlib.sha256(binary.read_bytes()).hexdigest()}))
sys.exit(int(failed))
