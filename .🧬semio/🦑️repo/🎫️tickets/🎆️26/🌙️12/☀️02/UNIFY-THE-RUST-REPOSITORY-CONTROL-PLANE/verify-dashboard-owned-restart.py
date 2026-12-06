"""🌀 Check a real private daemon's owned terminal receipt across restart."""
import json
import os
from pathlib import Path
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import time

binary, generated = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
assert sys.platform != "win32"
os.chdir(generated)


def wait(test, seconds=8):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        value = test()
        if value:
            return value
        time.sleep(0.02)
    raise AssertionError("deadline expired")


def send(peer, value):
    data = b"\x01" + json.dumps(value).encode()
    peer.sendall(struct.pack("<I", len(data)) + data)


def read(peer, buf):
    try:
        buf.extend(peer.recv(65536))
    except socket.timeout:
        return []
    messages = []
    while len(buf) >= 5:
        size = struct.unpack_from("<I", buf)[0]
        if len(buf) < size + 4:
            break
        kind, payload = buf[4], bytes(buf[5:size + 4])
        del buf[:size + 4]
        messages.append((kind, json.loads(payload) if kind == 1 else payload))
    return messages


def stop(child):
    if child.poll() is None:
        child.send_signal(signal.SIGINT)
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait(timeout=3)


with tempfile.TemporaryDirectory(prefix="dr-", dir=generated) as work:
    root = Path(work) / "r"
    root.mkdir()
    env = dict(os.environ, SEMIO_DASHBOARD_INSTANCE="", SEMIO_DASHBOARD_RUNTIME_DIR=".", SEMIO_LANGUAGE="en")
    marker = root / ".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/daemon.endpoint"
    children = []
    try:
        def start():
            child = subprocess.Popen([binary, "daemon", "serve", "--root", root], cwd=generated,
                                     env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
            children.append(child)
            def endpoint():
                if child.poll() is not None:
                    raise AssertionError(child.stderr.read().decode(errors="replace"))
                if not marker.exists():
                    return None
                text = marker.read_text().strip()
                return json.loads(text)["endpoint"] if text.startswith("{") else text
            return child, wait(endpoint)

        def connect(path):
            peer = socket.socket(socket.AF_UNIX)
            peer.settimeout(0.1)
            wait(lambda: peer.connect_ex(path) == 0)
            buf = bytearray()
            hello = wait(lambda: next((v for k, v in read(peer, buf) if k == 1 and v["type"] == "attached"), None))
            send(peer, dict(type="hello", client_id="receipt-proof", protocol=hello["protocol"], build_id=hello["build_id"]))
            send(peer, dict(type="watch"))
            send(peer, dict(type="attach", client_id="receipt-proof"))
            return peer, buf

        first, path = start()
        peer, buf = connect(path)
        command = dict(cmd=sys.executable, args=["-u", "-c", "print('receipt-proof-output', flush=True)"], cwd=str(root), env=[], cols=100, rows=30)
        send(peer, dict(type="spawn", session_id="receipt-proof", command=command))
        output = bytearray()
        receipt = None
        def finished():
            global receipt
            for kind, value in read(peer, buf):
                if kind == 2:
                    size = int.from_bytes(value[:2], "little")
                    if value[2:2 + size] == b"receipt-proof":
                        output.extend(value[2 + size:])
                elif value.get("type") == "session_changed":
                    row = value["session"]
                    if row["session_id"] == "receipt-proof" and row["status"] == "exited":
                        receipt = row
            return receipt and b"receipt-proof-output" in output
        wait(finished)
        peer.close()
        stop(first)
        assert first.returncode == 0, first.returncode
        second, path = start()
        peer, buf = connect(path)
        send(peer, dict(type="list"))
        restored = None
        def replayed():
            global restored
            for kind, value in read(peer, buf):
                if kind == 1 and value.get("type") == "sessions":
                    restored = next((row for row in value["sessions"] if row["session_id"] == "receipt-proof"), None)
            return restored
        wait(replayed)
        assert restored == receipt, (receipt, restored)
        send(peer, dict(type="subscribe", session_id="receipt-proof"))
        replay = bytearray()
        def replayed_output():
            for kind, value in read(peer, buf):
                if kind == 2:
                    size = int.from_bytes(value[:2], "little")
                    if value[2:2 + size] == b"receipt-proof":
                        replay.extend(value[2 + size:])
            return b"receipt-proof-output" in replay
        wait(replayed_output)
        print(json.dumps({"before": receipt, "after": restored, "outputObserved": True, "outputReplayed": True, "sameReceipt": True}))
        peer.close()
    finally:
        for child in reversed(children):
            stop(child)
