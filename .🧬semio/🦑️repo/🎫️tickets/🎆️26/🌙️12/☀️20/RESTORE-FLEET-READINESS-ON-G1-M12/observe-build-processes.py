import ctypes, time
lib = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
lib.proc_listchildpids.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_int]
lib.proc_name.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_uint32]
lib.proc_pidinfo.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_int]
class Task(ctypes.Structure):
    _fields_ = [(name, ctypes.c_uint64) for name in ("virtual", "resident", "user", "system", "threads_user", "threads_system")] + [("rest", ctypes.c_byte * 128)]
def crate(pid):
    mib = (ctypes.c_int * 3)(1, 49, pid)
    size = ctypes.c_size_t(262144)
    data = ctypes.create_string_buffer(size.value)
    if ctypes.CDLL(None).sysctl(mib, 3, data, ctypes.byref(size), None, 0) != 0: return None
    raw = data.raw[:size.value]
    argc = int.from_bytes(raw[:4], "little")
    values = [x.decode("utf-8", errors="replace") for x in raw[4:].split(b"\0") if x][:argc+1]
    for i, value in enumerate(values):
        if value == "--crate-name" and i + 1 < len(values): return values[i + 1]
        if value.startswith("--crate-name="): return value.split("=", 1)[1]
    return None
def children(pid):
    a = (ctypes.c_int * 4096)()
    n = lib.proc_listchildpids(pid, a, ctypes.sizeof(a))
    return list(a[:max(0, n)])
def collect(root):
    result, todo = {}, [root]
    while todo:
        pid = todo.pop()
        if pid in result or pid <= 0: continue
        name = ctypes.create_string_buffer(1024)
        lib.proc_name(pid, name, len(name))
        task = Task()
        got = lib.proc_pidinfo(pid, 4, 0, ctypes.byref(task), ctypes.sizeof(task))
        result[pid] = (name.value.decode(errors="replace"), task.user + task.system if got > 0 else None, task.resident if got > 0 else None)
        todo.extend(children(pid))
    return result
a = collect(20439)
time.sleep(2)
b = collect(20439)
for pid, (name, cpu, memory) in b.items():
    previous = a.get(pid)
    if True:
        print(pid, name, "cpu_delta_ns", None if previous is None or previous[1] is None or cpu is None else cpu - previous[1], "rss_bytes", memory, "crate", crate(pid) if name=="bun" else None)
print("descendants", len(b))
