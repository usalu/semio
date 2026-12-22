import ctypes, sys
lib = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
class Entry(ctypes.Structure):
    _fields_ = [("fd", ctypes.c_int32), ("type", ctypes.c_uint32)]
pid = int(sys.argv[1])
items = (Entry * 8192)()
size = lib.proc_pidinfo(pid, 1, 0, ctypes.byref(items), ctypes.sizeof(items))
print("pid", pid, "descriptors", size // ctypes.sizeof(Entry))
for item in items[:max(0, size // ctypes.sizeof(Entry))]:
    if item.type != 1: continue
    buf = ctypes.create_string_buffer(8192)
    n = lib.proc_pidfdinfo(pid, item.fd, 2, buf, len(buf))
    if n <= 0: continue
    for value in bytes(buf[:n]).split(b"\0"):
        if value.startswith(b"/") and any(word in value.lower() for word in (b"lock",b"jobserver",b"cargo")) and all(x >= 32 for x in value):
            print(item.fd, value.decode("utf-8", errors="replace"))
