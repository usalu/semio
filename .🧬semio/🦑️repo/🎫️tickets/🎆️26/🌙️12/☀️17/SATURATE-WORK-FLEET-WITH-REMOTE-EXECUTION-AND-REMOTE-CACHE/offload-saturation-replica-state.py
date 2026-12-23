"""🗂️ Counts the rows of a replica checkpoint (state.ckp) by operation and top folder. Read only. Usage: python3 -I offload-saturation-replica-state.py <state.ckp>"""
import struct,collections
import sys
b=open(sys.argv[1],"rb").read()
gen,count,files=struct.unpack_from("<III",b,12); parts=struct.unpack_from("<I",b,28)[0]
pos=96+parts*32; P={}
for i in range(parts):
    name=b[96+i*32:96+i*32+24].split(b"\0")[0].decode(); L=struct.unpack_from("<Q",b,96+i*32+24)[0]
    P[name]=(pos,L);pos+=L
part=lambda k:b[P[k][0]:P[k][0]+P[k][1]]
flags=part("files.flags")
starts=struct.unpack("<%dd"%(P["book.starts"][1]//8),part("book.starts"))
lengths=struct.unpack("<%dH"%(P["book.lengths"][1]//2),part("book.lengths"))
pages=part("book.pages")
path=lambda i:pages[int(starts[i]):int(starts[i])+lengths[i]].decode("utf-8","replace")
kind=lambda f:("absent" if not f&1 else {1:"put",2:"delete",3:"link",0:"?"}[(f>>1)&3])
C=collections.Counter(kind(f) for f in flags); print("paths",count,"file rows",len(flags),dict(C),"path bytes",sum(lengths))
def top(p):
    s=p.split("/")
    if s[0]==".git": return "/".join(s[:2])
    if s[0]==".cache" or s[0].startswith(".\U0001F9EC"): return "/".join(s[:3])
    return s[0]
for k in ("put","delete"):
    c=collections.Counter(top(path(i)) for i,f in enumerate(flags) if kind(f)==k)
    print(k,c.most_common(10))
print({k:round(L/1e6,1) for k,(o,L) in P.items() if L>5e5})
