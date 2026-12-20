from pathlib import Path
import csv
import ctypes
import os
import socket
import sqlite3
import signal
import struct
import sys
import tempfile
import time

def peer_pid(stream):
    if sys.platform == "darwin":
        return struct.unpack("i", stream.getsockopt(0, 2, 4))[0]
    return struct.unpack("iII", stream.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[0]

def birth(pid):
    if sys.platform == "darwin":
        proc = ctypes.CDLL("/usr/lib/libproc.dylib").proc_pidinfo
        proc.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_int]
        facts = ctypes.create_string_buffer(136)
        assert proc(pid, 3, 0, facts, len(facts)) == len(facts)
        assert struct.unpack_from("I", facts, 12)[0] == pid
        return struct.unpack_from("QQ", facts, 120)
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    assert fields[0] not in {"Z", "X", "x"}
    return int(fields[19])

def boot():
    if sys.platform == "darwin":
        timeval = struct.Struct("@qi4x")
        value = ctypes.create_string_buffer(timeval.size)
        size = ctypes.c_size_t(timeval.size)
        sysctl = ctypes.CDLL(None).sysctlbyname
        sysctl.argtypes = [ctypes.c_char_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_void_p, ctypes.c_size_t]
        assert sysctl(b"kern.boottime", value, ctypes.byref(size), None, 0) == 0
        assert size.value == timeval.size
        seconds, micros = timeval.unpack(value.raw)
        return seconds * 1000 + micros // 1000
    return next(int(line.split()[1]) * 1000 for line in Path("/proc/stat").read_text().splitlines() if line.startswith("btime "))

def measure(stream):
    pid = peer_pid(stream)
    initial = birth(pid)
    assert peer_pid(stream) == pid
    current = birth(pid)
    assert current == initial
    return pid, current, boot()

def exact(stream, expected, rows):
    actual_pid, actual_birth, actual_boot = measure(stream)
    expected_pid, expected_birth, expected_boot = expected
    candidates = {
        "parent": (expected_pid, expected_birth, expected_boot),
        "wrong-pid": (os.getpid(), expected_birth, expected_boot),
        "wrong-birth": (expected_pid, None, expected_boot),
        "wrong-boot": (expected_pid, expected_birth, expected_boot + 1),
    }
    oracle = sqlite3.connect(":memory:")
    try:
        for row in rows:
            pid, start, epoch = candidates[row["expected"]]
            matched, = oracle.execute(
                "SELECT (?1 IS ?4) AND (?2 IS ?5) AND (?3 IS ?6)",
                (pid, str(start), epoch, actual_pid, str(actual_birth), actual_boot),
            ).fetchone()
            assert bool(matched) == (row["verified"] == "yes"), row
    finally:
        oracle.close()

def fixture(rows):
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind("peer.sock")
        listener.listen(1)
        listener.settimeout(3)
        child = os.fork()
        if child == 0:
            try:
                listener.close()
                with socket.socket(socket.AF_UNIX) as wire:
                    wire.settimeout(3)
                    parent = os.getppid()
                    expected = parent, birth(parent), boot()
                    wire.connect("peer.sock")
                    exact(wire, expected, rows)
                    wire.sendall(b"claimed-pid=0\n")
                    assert wire.recv(1) == b"\x01"
                os._exit(0)
            except BaseException:
                import traceback
                traceback.print_exc()
                os._exit(1)
        reaped = False
        try:
            with listener.accept()[0] as wire:
                wire.settimeout(3)
                assert measure(wire) == (child, birth(child), boot())
                with wire.makefile("rb") as frames:
                    assert frames.readline(15) == b"claimed-pid=0\n"
                wire.sendall(b"\x01")
            deadline = time.monotonic() + 3
            while time.monotonic() < deadline:
                waited, status = os.waitpid(child, os.WNOHANG)
                if waited == child:
                    reaped = True
                    assert os.waitstatus_to_exitcode(status) == 0
                    return
                time.sleep(0.005)
            raise AssertionError("fixture client did not exit")
        finally:
            if not reaped:
                os.kill(child, signal.SIGKILL)
                os.waitpid(child, 0)

def main():
    if sys.platform not in {"darwin", "linux"}:
        raise SystemExit("Unix peer observations need macOS or Linux")
    with Path(sys.argv[1]).open(newline="") as file:
        rows = list(csv.DictReader(file, delimiter="\t"))
    generated = Path(__file__).resolve().parent / "🗑️generated"
    existed = generated.exists()
    generated.mkdir(exist_ok=True)
    before = Path.cwd()
    try:
        with tempfile.TemporaryDirectory(dir=generated) as scratch:
            try:
                os.chdir(scratch)
                fixture(rows)
            finally:
                os.chdir(before)
    finally:
        if not existed:
            try:
                generated.rmdir()
            except OSError:
                pass
    print(f"{sys.platform}: real Unix socket peers and birth checked in both directions, {len(rows)} vectors passed")

if __name__ == "__main__":
    main()
