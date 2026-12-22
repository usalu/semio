import ctypes, sys
lib = ctypes.CDLL(None, use_errno=True)
for pid in map(int,sys.argv[1:]):
    mib = (ctypes.c_int * 3)(1, 49, pid)
    size = ctypes.c_size_t(262144)
    data = ctypes.create_string_buffer(size.value)
    if lib.sysctl(mib, 3, data, ctypes.byref(size), None, 0) != 0:
        print(pid, "unavailable", ctypes.get_errno()); continue
    raw = data.raw[:size.value]
    argc = int.from_bytes(raw[:4], sys.byteorder)
    parts = raw[4:].split(b"\0")
    nonempty = [x.decode("utf-8", errors="replace") for x in parts if x]
    print(pid, "argc", argc, "executable", nonempty[0] if nonempty else "", "first_args", nonempty[1:4])
