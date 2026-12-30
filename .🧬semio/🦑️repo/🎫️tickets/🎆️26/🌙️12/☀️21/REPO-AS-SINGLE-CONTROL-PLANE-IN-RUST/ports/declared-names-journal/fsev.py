import ctypes as C, os, time, sys
cs=C.CDLL('/System/Library/Frameworks/CoreServices.framework/CoreServices'); cf=C.CDLL('/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation'); ds=C.CDLL('/usr/lib/system/libdispatch.dylib')
P=C.c_void_p
cf.CFStringCreateWithCString.restype=P; cf.CFStringCreateWithCString.argtypes=[P,C.c_char_p,C.c_uint32]
cf.CFArrayCreate.restype=P; cf.CFArrayCreate.argtypes=[P,C.POINTER(P),C.c_long,P]
CB=C.CFUNCTYPE(None,P,P,C.c_size_t,P,C.POINTER(C.c_uint32),C.POINTER(C.c_uint64))
cs.FSEventStreamCreate.restype=P; cs.FSEventStreamCreate.argtypes=[P,CB,P,P,C.c_uint64,C.c_double,C.c_uint32]
cs.FSEventsGetCurrentEventId.restype=C.c_uint64
cs.FSEventsGetLastEventIdForDeviceBeforeTime.restype=C.c_uint64; cs.FSEventsGetLastEventIdForDeviceBeforeTime.argtypes=[C.c_int32,C.c_double]
for f in ('FSEventStreamStart','FSEventStreamStop','FSEventStreamInvalidate','FSEventStreamRelease'): getattr(cs,f).argtypes=[P]
cs.FSEventStreamSetDispatchQueue.argtypes=[P,P]
ds.dispatch_queue_create.restype=P; ds.dispatch_queue_create.argtypes=[C.c_char_p,P]
root=os.getcwd()
def replay(back):
    since=cs.FSEventsGetLastEventIdForDeviceBeforeTime(os.stat(root).st_dev, time.time()-back)
    assert since, "no id"
    print("since", since, "now", cs.FSEventsGetCurrentEventId(), flush=True)
    done=[0]; got=[0,0]; paths=[]
    def cb(st,info,n,pp,flags,ids):
        a=C.cast(pp,C.POINTER(C.c_char_p))
        for i in range(n):
            if flags[i]&0x10: done[0]=time.time(); continue
            got[0]+=1; got[1]|=flags[i]&0xf; paths.append((a[i],flags[i]))
    c=CB(cb)
    s=cf.CFStringCreateWithCString(None,root.encode(),0x08000100)
    arr=cf.CFArrayCreate(None,(P*1)(s),1,C.c_void_p.in_dll(cf,'kCFTypeArrayCallBacks') and C.addressof(C.c_char.in_dll(cf,'kCFTypeArrayCallBacks')))
    start=time.time()
    st=cs.FSEventStreamCreate(None,c,None,arr,since,0.01,0x2|0x10)
    q=ds.dispatch_queue_create(b'probe',None); cs.FSEventStreamSetDispatchQueue(st,q); cs.FSEventStreamStart(st)
    while not done[0] and time.time()-start<20: time.sleep(0.002)
    took=(done[0] or time.time())-start
    cs.FSEventStreamStop(st); cs.FSEventStreamInvalidate(st); cs.FSEventStreamRelease(st)
    excluded={'.git','.🧬semio','.nx','.cache','.r','node_modules','dist','target','.venv','venv','__pycache__','temp','🗑️generated','.tmp'}
    kept=[p for p,f in paths if not (set(p.decode('utf-8','replace')[len(root)+1:].split('/')[:-1])&excluded)]
    cfg=[p for p in kept if p.endswith(('📋️project.json'.encode(),b'Cargo.toml'))]
    dirs=[(p,f) for p,f in paths if p in set(kept) and f&0x20000 and f&(0x100|0x800|0x200)]
    sys.stdout.flush(); print(f"back {back:6}s done={bool(done[0])} {took*1000:7.0f} ms events {got[0]:7} relevant-dir {len(kept):6} config {len(cfg):4} folder-moves {len(dirs):5} lost-flags {got[1]:x}")
for back in [int(a) for a in sys.argv[1:]]: replay(back)
