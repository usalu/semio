import ctypes, json, subprocess
from ctypes import wintypes as w
class Lock(ctypes.Structure):
    _fields_ = [("ObjectName", w.WCHAR * 128), ("Timeout", ctypes.c_longlong), ("Alertable", w.BOOL)]
class Thread(ctypes.Structure):
    _fields_ = [("ProcessId", w.DWORD), ("ThreadId", w.DWORD), ("WaitTime", w.DWORD), ("ContextSwitches", w.DWORD)]
class U(ctypes.Union):
    _fields_ = [("LockObject", Lock), ("ThreadObject", Thread)]
class Node(ctypes.Structure):
    _anonymous_ = ("u",)
    _fields_ = [("ObjectType", w.DWORD), ("ObjectStatus", w.DWORD), ("u", U)]
api = ctypes.WinDLL("advapi32", use_last_error=True)
api.OpenThreadWaitChainSession.argtypes = [w.DWORD, ctypes.c_void_p]
api.OpenThreadWaitChainSession.restype = w.HANDLE
api.GetThreadWaitChain.argtypes = [w.HANDLE, ctypes.c_size_t, w.DWORD, w.DWORD, ctypes.POINTER(w.DWORD), ctypes.POINTER(Node), ctypes.POINTER(w.BOOL)]
api.GetThreadWaitChain.restype = w.BOOL
api.CloseThreadWaitChainSession.argtypes = [w.HANDLE]
cmd = "(Get-Process -Id 73468 -ErrorAction SilentlyContinue).Threads | Select-Object -ExpandProperty Id | ConvertTo-Json -Compress"
rows = json.loads(subprocess.run(["powershell","-NoProfile","-Command",cmd],capture_output=True,text=True,check=True).stdout)
session = api.OpenThreadWaitChainSession(0, None)
for tid in rows if isinstance(rows,list) else [rows]:
    count = w.DWORD(16); nodes = (Node * 16)(); cycle = w.BOOL()
    ok = api.GetThreadWaitChain(session, 0, 0, tid, ctypes.byref(count), nodes, ctypes.byref(cycle))
    print(json.dumps({"thread":tid,"ok":bool(ok),"error":ctypes.get_last_error() if not ok else 0,"cycle":bool(cycle.value),"chain":[{"type":n.ObjectType,"status":n.ObjectStatus,"pid":n.ThreadObject.ProcessId,"tid":n.ThreadObject.ThreadId} for n in nodes[:count.value]]}))
api.CloseThreadWaitChainSession(session)
