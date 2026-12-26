import sys,re
sys.path.insert(0,sys.argv[1])
from wasmstack import parse,leb,sleb
m,imports,code,_=parse(sys.argv[2])
p=8;segs=[]
while p<len(m):
    sid=m[p];p+=1;size,p=leb(m,p);end=p+size
    if sid==11:
        n,q=leb(m,p)
        for _ in range(n):
            fl,q=leb(m,q)
            off=None
            if fl==0:
                assert m[q]==0x41;off,q=sleb(m,q+1);assert m[q]==0x0b;q+=1
            l,q=leb(m,q);segs.append((off,q,l));q+=l
    p=end
def rd(a,n):
    for off,q,l in segs:
        if off is not None and off<=a and a+n<=off+l:return m[q+a-off:q+a-off+n]
    return None
def u32(a):
    b=rd(a,4);return None if b is None else int.from_bytes(b,'little')
def location(a):
    ptr,ln,line,col=(u32(a),u32(a+4),u32(a+8),u32(a+12))
    if None in(ptr,ln,line,col) or not(4<ln<400) or not(0<line<20000) or not(0<col<2000):return None
    s=rd(ptr,ln)
    if s is None or not s.endswith(b'.rs'):return None
    return "%s:%d"%(s.decode('utf-8','replace'),line)
def constants(fn):
    s,e=code[fn-imports];body=m[s:e];out=[]
    for mm in re.finditer(rb'\x41',body):
        try:v,r=sleb(body,mm.end())
        except IndexError:continue
        if 0x1000<v<len(m):out.append(v)
    return out
def describe(fn,limit=6):
    locs=[];texts=[]
    cs=constants(fn)
    for i,v in enumerate(cs):
        l=location(v)
        if l and l not in locs:locs.append(l)
        if not l and i+1<len(cs):pass
    for i,v in enumerate(cs):
        for w in cs[i+1:i+3]:
            if 6<w<200:
                t=rd(v,w)
                if t and re.fullmatch(rb'[ -~]{7,200}',t) and t not in texts:texts.append(t)
    short=[l.split('🔨️modules/')[-1].split('🔌️plugins/')[-1] for l in locs[:limit]]
    return short,[t.decode() for t in texts[:3]]
if __name__=="__main__":
    for i,tok in enumerate(sys.argv[3:]):
        fn,off=tok.split(':');fn=int(fn);s,e=code[fn-imports]
        l,t=describe(fn)
        print(i,fn,"size",e-s,"+%d"%(int(off,16)-s),l,t)
