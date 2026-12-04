import ctypes
import sys
from ctypes import wintypes

class Lock(ctypes.Structure):
    _fields_ = [("name", wintypes.WCHAR * 128), ("timeout", ctypes.c_longlong), ("alertable", wintypes.BOOL)]

class Thread(ctypes.Structure):
    _fields_ = [("process", wintypes.DWORD), ("thread", wintypes.DWORD), ("wait", wintypes.DWORD), ("switches", wintypes.DWORD)]

class Detail(ctypes.Union):
    _fields_ = [("lock", Lock), ("thread", Thread)]

class Node(ctypes.Structure):
    _anonymous_ = ("detail",)
    _fields_ = [("kind", ctypes.c_int), ("status", ctypes.c_int), ("detail", Detail)]

api = ctypes.WinDLL("advapi32", use_last_error=True)
api.OpenThreadWaitChainSession.restype = wintypes.HANDLE
api.GetThreadWaitChain.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD, ctypes.POINTER(wintypes.DWORD), ctypes.POINTER(Node), ctypes.POINTER(wintypes.BOOL)]
api.CloseThreadWaitChainSession.argtypes = [wintypes.HANDLE]
session = api.OpenThreadWaitChainSession(0, None)
if not session:
    raise ctypes.WinError(ctypes.get_last_error())
try:
    for arg in sys.argv[1:]:
        nodes = (Node * 16)()
        count = wintypes.DWORD(16)
        cycle = wintypes.BOOL()
        if not api.GetThreadWaitChain(session, None, 0, int(arg), ctypes.byref(count), nodes, ctypes.byref(cycle)):
            print(arg, "error", ctypes.get_last_error())
            continue
        print(arg, "cycle", bool(cycle.value), [(n.kind, n.status, (n.thread.process, n.thread.thread) if n.kind == 8 else n.lock.name) for n in nodes[:count.value]])
finally:
    api.CloseThreadWaitChainSession(session)
