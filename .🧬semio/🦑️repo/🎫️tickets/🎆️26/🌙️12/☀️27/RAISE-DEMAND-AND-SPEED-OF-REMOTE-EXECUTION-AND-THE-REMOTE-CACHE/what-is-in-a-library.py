import os,struct,collections,sys
S=os.path.expanduser("~/.cache/semio/cas/v1/o/");U=[l.rstrip("\n").split("\t") for l in open(os.path.expanduser("~/.local/share/semio/rce-logs/20261228/uploads.tsv"))]
import json
want={r[0]:r for r in U if r[4]=="archive" and int(r[3])>2e7};M={}
with open(".cache/b/p/m/fleet/cache-server/v1/.retention/index.snapshot.jsonl",errors="replace") as f:
    f.readline()
    for l in f:
        r=json.loads(l)
        if isinstance(r,list) and r[0] in want:M[r[0]]=r[3]
def segs(b):
    o=collections.Counter()
    if b[:4]!=b"\xcf\xfa\xed\xfe":return {"nonmacho":len(b)}
    n=struct.unpack_from("<I",b,16)[0];p=32;sec=0;sym=0
    for _ in range(n):
        c,z=struct.unpack_from("<II",b,p)
        if c==0x19:
            ns=struct.unpack_from("<I",b,p+64)[0]
            for i in range(ns):
                q=p+72+80*i;s=b[q:q+16].rstrip(b"\0").decode();g=b[q+16:q+32].rstrip(b"\0").decode();sz=struct.unpack_from("<Q",b,q+40)[0];nr=struct.unpack_from("<I",b,q+60)[0]
                o["debug info" if g=="__DWARF" else "code" if s=="__text" else "constants"]+=sz;o["relocations"]+=nr*8
        elif c==2:
            so,ns,sto,ss=struct.unpack_from("<IIII",b,p+8);o["symbols"]+=ns*16+ss
        p+=z
    o["rest"]=len(b)-sum(o.values());return o
T=collections.Counter();seen=set();n=0
for k,r in sorted(want.items(),key=lambda i:-int(i[1][3])):
    if k not in M or n>=int(sys.argv[1]):continue
    p=max((S+d[:2]+"/"+d[2:] for d in M[k]["refs"] if os.path.exists(S+d[:2]+"/"+d[2:])),key=lambda q:os.stat(q).st_size,default=None)
    if not p or p in seen:continue
    seen.add(p);o=collections.Counter()
    with open(p,"rb") as f:
        z=os.fstat(f.fileno()).st_size
        if f.read(8)!=b"!<arch>\n":continue
        while f.tell()<z:
            h=f.read(60)
            if len(h)<60 or not h[48:58].strip().isdigit():break
            s=int(h[48:58]);at=f.tell();nm=h[:16].decode("latin1").strip();e=int(nm[3:]) if nm.startswith("#1/") else 0
            name=f.read(e).rstrip(b"\0").decode("latin1") if e else nm;b=f.read(s-e)
            if name.endswith(".o"):o.update(segs(b))
            else:o["metadata/index"]+=s
            f.seek(at+s+(s&1))
    n+=1;T.update(o)
    if n<=4:print(round(z/1e6),{a:round(b/1e6) for a,b in o.most_common()})
s=sum(T.values());print("archives",n,round(s/1e9,2),"GB",{a:f"{100*b/s:.0f} %" for a,b in T.most_common()})
