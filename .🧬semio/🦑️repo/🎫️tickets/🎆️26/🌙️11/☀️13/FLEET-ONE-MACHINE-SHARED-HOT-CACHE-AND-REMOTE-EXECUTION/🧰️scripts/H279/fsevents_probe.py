import ctypes,ctypes.util,sys,time,os,threading
cf=ctypes.CDLL(ctypes.util.find_library("CoreFoundation"));cs=ctypes.CDLL(ctypes.util.find_library("CoreServices"))
cf.CFStringCreateWithCString.restype=ctypes.c_void_p;cf.CFStringCreateWithCString.argtypes=[ctypes.c_void_p,ctypes.c_char_p,ctypes.c_uint32]
cf.CFArrayCreate.restype=ctypes.c_void_p;cf.CFArrayCreate.argtypes=[ctypes.c_void_p,ctypes.POINTER(ctypes.c_void_p),ctypes.c_long,ctypes.c_void_p]
cf.CFRunLoopGetCurrent.restype=ctypes.c_void_p;cf.CFRunLoopRunInMode.argtypes=[ctypes.c_void_p,ctypes.c_double,ctypes.c_ubyte]
cs.FSEventStreamCreate.restype=ctypes.c_void_p
CB=ctypes.CFUNCTYPE(None,ctypes.c_void_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_void_p,ctypes.c_void_p,ctypes.c_void_p)
cs.FSEventStreamCreate.argtypes=[ctypes.c_void_p,CB,ctypes.c_void_p,ctypes.c_void_p,ctypes.c_uint64,ctypes.c_double,ctypes.c_uint32]
cs.FSEventStreamScheduleWithRunLoop.argtypes=[ctypes.c_void_p,ctypes.c_void_p,ctypes.c_void_p]
cs.FSEventStreamStart.argtypes=[ctypes.c_void_p];cs.FSEventStreamStart.restype=ctypes.c_ubyte
root=sys.argv[1];n=int(sys.argv[2]) if len(sys.argv)>2 else 50
count=[0]
def cb(stream,info,num,paths,flags,ids):
    count[0]+=num
    pa=ctypes.cast(paths,ctypes.POINTER(ctypes.c_char_p));fl=ctypes.cast(flags,ctypes.POINTER(ctypes.c_uint32))
    for i in range(min(num,3)):print(' ev',pa[i],hex(fl[i]))
cbf=CB(cb)
s=cf.CFStringCreateWithCString(None,root.encode(),0x08000100)
arr=(ctypes.c_void_p*1)(s);a=cf.CFArrayCreate(None,arr,1,None)
st=cs.FSEventStreamCreate(None,cbf,None,a,0xFFFFFFFFFFFFFFFF,0.1,0x2|0x10)
mode=ctypes.c_void_p.in_dll(cf,"kCFRunLoopDefaultMode")
cs.FSEventStreamScheduleWithRunLoop(st,cf.CFRunLoopGetCurrent(),mode)
print("started",cs.FSEventStreamStart(st))
d=os.path.join(root,"probe");os.makedirs(d,exist_ok=True)
for step in range(12):
    cf.CFRunLoopRunInMode(mode,0.5,0)
    if step>=2 and step<2+n//5:
        for j in range(5):open(os.path.join(d,f"f{step}-{j}"),"w").write("x"*100)
cf.CFRunLoopRunInMode(mode,1.0,0)
import shutil;shutil.rmtree(d,ignore_errors=True)
print("events",count[0],"for",n,"files in",root)
