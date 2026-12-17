"""🔒️ Independently probe a shared or exclusive nonblocking operating-system file lock."""
import os
import sys

with open(sys.argv[1], "r+b") as file:
    shared = sys.argv[2] == "shared"
    if os.name == "nt":
        import ctypes
        import msvcrt

        class Overlapped(ctypes.Structure):
            _fields_ = [("internal", ctypes.c_size_t), ("high", ctypes.c_size_t), ("offset", ctypes.c_uint32), ("offset_high", ctypes.c_uint32), ("event", ctypes.c_void_p)]

        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        lock = kernel.LockFileEx
        lock.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_uint32, ctypes.POINTER(Overlapped)]
        lock.restype = ctypes.c_int
        overlap = Overlapped()
        acquired = bool(lock(msvcrt.get_osfhandle(file.fileno()), 1 | (0 if shared else 2), 0, 0xffffffff, 0xffffffff, ctypes.byref(overlap)))
        if not acquired and ctypes.get_last_error() != 33:
            raise ctypes.WinError(ctypes.get_last_error())
    else:
        import fcntl
        try:
            fcntl.flock(file, (fcntl.LOCK_SH if shared else fcntl.LOCK_EX) | fcntl.LOCK_NB)
            acquired = True
        except BlockingIOError:
            acquired = False
    print(str(acquired).lower())
