"""⏳ Begin public qualification as soon as the active build publishes its exact source."""
import json
import os
from pathlib import Path
import sys
import time

def running(pid):
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
        kernel.WaitForSingleObject.restype = wintypes.DWORD
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        handle = kernel.OpenProcess(0x00100000, False, pid)
        if not handle:
            error = ctypes.get_last_error()
            if error == 87:
                return False
            raise ctypes.WinError(error)
        try:
            status = kernel.WaitForSingleObject(handle, 0)
            if status not in (0, 258):
                raise ctypes.WinError(ctypes.get_last_error())
            return status == 258
        finally:
            kernel.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


ticket = Path(__file__).resolve().parent
pid = int(sys.argv[1])
repo, binary, cut = map(Path, sys.argv[2:5])
expected = json.loads((cut/".snapshot.json").read_bytes())["digest"]
assert len(expected) == 64 and cut.name == expected[:12]
receipt = binary.with_name("release-source.json")
while True:
    try:
        current = json.loads(receipt.read_bytes())
    except (FileNotFoundError, json.JSONDecodeError):
        current = {}
    if current.get("source") == expected:
        os.execv(sys.executable, [sys.executable, str(ticket/"qualify-release.py"), str(repo), str(binary), str(cut), *sys.argv[5:]])
    if not running(pid):
        raise SystemExit(f"Build process {pid} ended before the selected source was published")
    time.sleep(2)
