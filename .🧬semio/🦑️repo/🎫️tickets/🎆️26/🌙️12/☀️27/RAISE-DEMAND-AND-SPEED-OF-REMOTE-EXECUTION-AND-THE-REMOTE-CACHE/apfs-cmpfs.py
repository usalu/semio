import os,sys,hashlib,subprocess,time,shutil,mmap,ctypes,fcntl,struct
D=sys.argv[1]
def d(p):return hashlib.sha256(open(p,"rb").read()).hexdigest()
os.makedirs(D+"/packed",exist_ok=True);G={}
for n in sorted(os.listdir(D+"/plain")):
    s,t=f"{D}/plain/{n}",f"{D}/packed/{n}";a=time.time();r=subprocess.run(["/usr/bin/ditto","--noclone","--hfsCompression",s,t],capture_output=True,text=True);z=time.time()-a
    p,q=os.stat(s),os.stat(t);g=">50" if p.st_size>5e7 else "10-50" if p.st_size>1e7 else "1-10";v=G.setdefault(g,[0,0,0,0]);v[0]+=1;v[1]+=p.st_size;v[2]+=q.st_blocks*512;v[3]+=z
    if n in("01.rlib","13.rlib","18.rlib"):
        L=ctypes.CDLL(None,use_errno=True);b=ctypes.create_string_buffer(64);k=L.getxattr(t.encode(),b"com.apple.decmpfs",b,64,0,0x20);print(n,"flags",hex(q.st_flags),"decmpfs",k,b.raw[:16].hex(),"type",struct.unpack_from("<I",b.raw,4)[0] if k>8 else None,"same hash",d(s)==d(t),"size kept",p.st_size==q.st_size,r.stderr[:100])
for g,(n,a,b,z) in G.items():print(g,"n",n,round(a/1e6),"MB ->",f"{100*b/a:.0f} %",round(a/1e6/z),"MB/s")
print("sum",f"{100*sum(v[2] for v in G.values())/sum(v[1] for v in G.values()):.1f} %")
def cold(p):
    f=os.open(p,os.O_RDONLY);L=ctypes.CDLL(None);n=os.fstat(f).st_size;L.mmap.restype=ctypes.c_void_p;L.mmap.argtypes=[ctypes.c_void_p,ctypes.c_size_t,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_longlong];m=L.mmap(None,n,1,1,f,0);L.msync.argtypes=[ctypes.c_void_p,ctypes.c_size_t,ctypes.c_int];L.msync(m,n,2);L.munmap.argtypes=[ctypes.c_void_p,ctypes.c_size_t];L.munmap(m,n);os.close(f)
def rd(p):
    a=time.time()
    with open(p,"rb",buffering=0) as f:
        while f.read(1<<20):pass
    return time.time()-a
def mm(p):
    a=time.time();f=open(p,"rb");m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ);s=0
    for i in range(0,len(m),16384):s+=m[i]
    m.close();return time.time()-a
for n in("13.rlib","17.rlib","18.rlib","20.rlib"):
    o=[n]
    for w in("plain","packed"):
        p=f"{D}/{w}/{n}";z=os.stat(p).st_size/1e6;cold(p);a=rd(p);b=rd(p);cold(p);c=mm(p);e=mm(p);o.append(f"{w}: read {z/a:.0f} then warm {z/b:.0f}, mmap {z/c:.0f} then warm {z/e:.0f} MB/s")
    print(*o)
s=f"{D}/packed/18.rlib";v=os.statvfs(D);a=time.time();subprocess.run(["/bin/cp","-c",s,D+"/clone.rlib"],check=True);z=time.time()-a;q=os.stat(D+"/clone.rlib")
print("clone",round(z*1000),"ms blocks",round(q.st_blocks*512/1e6),"MB flags",hex(q.st_flags),"same",d(s)==d(D+"/clone.rlib"))
a=time.time()
with open(D+"/clone.rlib","r+b") as f:f.seek(1000);f.write(b"x")
q=os.stat(D+"/clone.rlib");w=os.stat(s);print("one byte written to the clone:",round((time.time()-a)*1000),"ms, blocks now",round(q.st_blocks*512/1e6),"MB flags",hex(q.st_flags),"; source",round(w.st_blocks*512/1e6),"MB flags",hex(w.st_flags),"source intact",d(s)==d(f"{D}/plain/18.rlib"))
subprocess.run(["/bin/ln",s,D+"/hard.rlib"]);print("hard link flags",hex(os.stat(D+"/hard.rlib").st_flags))
