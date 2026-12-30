import sys,time,re,os
src=open(""+__import__("os").path.dirname(__import__("os").path.abspath(__file__))+"/apfs-direct.py").read().split("for name,algo,typ,mark")[0];sys.argv=["x",sys.argv[1]];exec(src)
for n in("06.rlib","13.rlib","17.rlib"):
    x=open(f"{D}/plain/{n}","rb").read()
    for name,algo,mark in(("lzvn",0x900,b"\x06"),("lzfse",0x801,b"\xff")):
        a,b=time.process_time(),time.time();z=pack(x,algo,mark);c,w=time.process_time()-a,time.time()-b
        print(n,round(len(x)/1e6),"MB",name,f"{100*len(z)/len(x):.0f} %",round(len(x)/1e6/c),"MB per CPU second,",round(len(x)/1e6/w),"MB/s by the clock")
def cputime(p):
    os.system("")
    a=time.process_time();f=open(p,"rb",buffering=0)
    while f.read(1<<20):pass
    return time.process_time()-a
def drop(p):
    f=os.open(p,os.O_RDONLY);n=os.fstat(f).st_size;S.mmap.restype=ctypes.c_void_p;S.mmap.argtypes=[ctypes.c_void_p,ctypes.c_size_t,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_longlong];S.msync.argtypes=[ctypes.c_void_p,ctypes.c_size_t,ctypes.c_int];m=S.mmap(None,n,1,1,f,0);S.msync(m,n,2);S.munmap.argtypes=[ctypes.c_void_p,ctypes.c_size_t];S.munmap(m,n);os.close(f)
z=os.stat(D+"/plain/18.rlib").st_size/1e6
for p in("plain/18.rlib","packed/18.rlib","direct/lzfse-18.rlib"):drop(f"{D}/{p}");c=cputime(f"{D}/{p}");print("read cold",p,round(c,2),"CPU s =",round(z/max(c,1e-3)),"MB per CPU second")
