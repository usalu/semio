import os,sys,hashlib,time,ctypes,struct
from concurrent.futures import ThreadPoolExecutor
D=sys.argv[1];os.makedirs(D+"/direct",exist_ok=True)
S=ctypes.CDLL(None,use_errno=True);C=ctypes.CDLL("/usr/lib/libcompression.dylib")
C.compression_encode_buffer.restype=ctypes.c_size_t;C.compression_encode_buffer.argtypes=[ctypes.c_char_p,ctypes.c_size_t,ctypes.c_void_p,ctypes.c_size_t,ctypes.c_char_p,ctypes.c_int]
C.compression_encode_scratch_buffer_size.restype=ctypes.c_size_t
S.fsetxattr.argtypes=[ctypes.c_int,ctypes.c_char_p,ctypes.c_char_p,ctypes.c_size_t,ctypes.c_uint32,ctypes.c_int];S.fchflags.argtypes=[ctypes.c_int,ctypes.c_uint]
class RU(ctypes.Structure):_fields_=[("u",ctypes.c_uint8*16)]+[(n,ctypes.c_uint64) for n in("ut","st","piw","iw","pg","wired","rss","foot","start","exit","cut","cst","cpiw","ciw","cpg","cel","rd","wr")]+[("x",ctypes.c_uint64*40)]
def written():
    r=RU();S.proc_pid_rusage(os.getpid(),2,ctypes.byref(r));return r.wr
K=65536
def pack(data,algo,mark):
    a=ctypes.create_string_buffer(data,len(data));base=ctypes.addressof(a);out=[];sc=ctypes.create_string_buffer(C.compression_encode_scratch_buffer_size(algo)+1);dst=ctypes.create_string_buffer(K+1024)
    for o in range(0,len(data),K):
        n=min(K,len(data)-o);z=C.compression_encode_buffer(dst,K+1024,base+o,n,sc,algo);out.append(dst.raw[:z] if 0<z<n else mark+data[o:o+n])
    p=(len(out)+1)*4;t=[p]
    for c in out:p+=len(c);t.append(p)
    return struct.pack(f"<{len(t)}I",*t)+b"".join(out)
def store(path,data,algo,typ,mark):
    a=time.time();body=pack(data,algo,mark);b=time.time()
    f=os.open(path,os.O_CREAT|os.O_EXCL|os.O_RDWR,0o644)
    with open(path+"/..namedfork/rsrc","wb",buffering=0) as r:
        v=memoryview(body)
        while v:v=v[r.write(v):]
    h=struct.pack("<IIQ",0x636d7066,typ,len(data))
    if S.fsetxattr(f,b"com.apple.decmpfs",h,16,0,0x20)!=0:raise OSError(ctypes.get_errno(),"decmpfs")
    if S.fchflags(f,0x20)!=0:raise OSError(ctypes.get_errno(),"flags")
    os.fsync(f);os.close(f);return b-a,time.time()-b
for name,algo,typ,mark in(("lzvn",0x900,8,b"\x06"),("lzfse",0x801,12,b"\xff")):
    G={};bad=0;w=written()
    for n in sorted(os.listdir(D+"/plain")):
        x=open(f"{D}/plain/{n}","rb").read();t=f"{D}/direct/{name}-{n}"
        c,i=store(t,x,algo,typ,mark);q=os.stat(t);ok=q.st_size==len(x) and hashlib.sha256(open(t,"rb").read()).digest()==hashlib.sha256(x).digest();bad+=not ok
        g=">50" if len(x)>5e7 else "10-50" if len(x)>1e7 else "1-10";v=G.setdefault(g,[0,0,0,0,0]);v[0]+=1;v[1]+=len(x);v[2]+=q.st_blocks*512;v[3]+=c;v[4]+=i
    print(name,"wrong",bad,"written by this process",round((written()-w)/1e6),"MB",{g:f"{100*v[2]/v[1]:.0f} % compress {v[1]/1e6/v[3]:.0f} MB/s write {v[4]*1000/v[0]:.0f} ms each" for g,v in G.items()},"sum",f"{100*sum(v[2] for v in G.values())/sum(v[1] for v in G.values()):.1f} %")
