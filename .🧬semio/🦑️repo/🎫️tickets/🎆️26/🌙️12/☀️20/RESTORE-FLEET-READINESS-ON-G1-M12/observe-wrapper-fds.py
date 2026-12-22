from pathlib import Path
import collections,ctypes,runpy
root=Path(__file__).parent
scope=runpy.run_path(str(root/"observe-build-processes.py"))
lib=scope["lib"]
class Entry(ctypes.Structure):
    _fields_=[("fd",ctypes.c_int32),("type",ctypes.c_uint32)]
for pid,(name,_,_) in scope["b"].items():
    crate=scope["crate"](pid) if name=="bun" else None
    if not crate: continue
    entries=(Entry*2048)();size=lib.proc_pidinfo(pid,1,0,ctypes.byref(entries),ctypes.sizeof(entries));counts=collections.Counter();paths=set()
    for item in entries[:max(0,size//ctypes.sizeof(Entry))]:
        counts[item.type]+=1
        if item.type!=1: continue
        buf=ctypes.create_string_buffer(8192);n=lib.proc_pidfdinfo(pid,item.fd,2,buf,len(buf))
        if n>0:
            for value in bytes(buf[:n]).split(b"\0"):
                if value.startswith(b"/") and any(word in value.lower() for word in (b"lock",b"jobserver",b"cargo")) and all(x>=32 for x in value): paths.add(value.decode("utf-8",errors="replace"))
    print("wrapper",pid,"crate",crate,"fd_types",dict(counts),"paths",sorted(paths)[:8])
