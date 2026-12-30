import ctypes
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

root_pid = int(sys.argv[1])
rows = subprocess.check_output(["/bin/ps", "-axo", "pid=,ppid=,comm="], text=True)
processes = {}
for row in rows.splitlines():
    pid, parent, command = row.strip().split(maxsplit=2)
    processes[int(pid)] = (int(parent), Path(command).name)

if root_pid not in processes:
    sys.exit("managed process is absent from the current host snapshot")

descendants = {root_pid}
while True:
    found = {pid for pid, (parent, _) in processes.items() if parent in descendants} - descendants
    if not found:
        break
    descendants.update(found)

lib = ctypes.CDLL(None, use_errno=True)
lib.sysctl.argtypes = [ctypes.POINTER(ctypes.c_int), ctypes.c_uint, ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_void_p, ctypes.c_size_t]
keys = (b"SEMIO_HOST_CAPACITY_GRANT", b"SEMIO_HOST_CAPACITY_DIRECTORY")

def capacity_identity(pid):
    if sys.platform != "darwin":
        data = Path(f"/proc/{pid}/environ").read_bytes()
        fields = data.split(bytes([0]))
    else:
        mib = (ctypes.c_int * 3)(1, 49, pid)
        maximum = ctypes.c_size_t(0)
        if lib.sysctl(mib, 3, None, ctypes.byref(maximum), None, 0) != 0:
            return {}
        buffer = ctypes.create_string_buffer(maximum.value)
        if lib.sysctl(mib, 3, buffer, ctypes.byref(maximum), None, 0) != 0:
            return {}
        data = buffer.raw[:maximum.value]
        argument_count = struct.unpack_from("i", data)[0]
        offset = data.index(bytes([0]), 4)
        while offset < len(data) and data[offset] == 0:
            offset += 1
        fields = data[offset:].split(bytes([0]))[argument_count:]
    return {key: os.fsdecode(row[len(key) + 1:]) for key in keys for row in fields if row.startswith(key + b"=")}

def executable_path(pid):
    if sys.platform != "darwin":
        return os.readlink(f"/proc/{pid}/exe")
    probe = ctypes.CDLL("libproc.dylib", use_errno=True)
    probe.proc_pidpath.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_uint]
    result = ctypes.create_string_buffer(4096)
    return os.fsdecode(result.value) if probe.proc_pidpath(pid, result, len(result)) > 0 else "unavailable"

for pid in sorted(descendants):
    parent, command = processes[pid]
    try:
        identity = capacity_identity(pid)
    except OSError:
        continue
    grant = identity.get(keys[0])
    directory = identity.get(keys[1])
    if grant and not re.fullmatch(r"[a-z0-9-]{1,128}", grant):
        grant = "<unexpected grant identifier>"
    if directory and not directory.startswith("/"):
        directory = "<non-absolute capacity directory>"
    exists = bool(directory and grant and (Path(directory) / "grants" / (grant + ".json")).is_file())
    print(pid, parent, command, "grant", grant or "-", "ledger", directory or "-", "grant exists", exists)
    if command == "repo":
        print("repo executable", executable_path(pid))
