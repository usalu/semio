"""🗺️ Names the functions of a stripped core module inside a component by the panic locations they reference, and sums a guest profile by source
file: wasm-functions.py <component.wasm> <server.log> [rows]."""
import re,struct,sys,collections

def leb(b,i,signed=False):
    r=s=0
    while True:
        x=b[i];i+=1;r|=(x&0x7f)<<s;s+=7
        if x<128:
            if signed and x&0x40: r-=1<<s
            return r,i

def modules(b):
    if b[4:8]==b'\x01\x00\x00\x00': yield b; return
    i=8
    while i<len(b):
        kind=b[i];n,i=leb(b,i+1);body=b[i:i+n];i+=n
        if kind==1: yield body

def sections(m):
    i=8
    while i<len(m):
        kind=m[i];n,i=leb(m,i+1);yield kind,m[i:i+n];i+=n

b=open(sys.argv[1],'rb').read()
m=max(modules(b),key=len)
imports=0;code=None;data=[]
for kind,s in sections(m):
    if kind==2:
        count,i=leb(s,0)
        for _ in range(count):
            for _ in range(2): n,i=leb(s,i);i+=n
            what=s[i];i+=1
            if what==0: _,i=leb(s,i);imports+=1
            elif what==1: i+=1;f,i=leb(s,i);_,i=leb(s,i); 
            elif what==2: f,i=leb(s,i);_,i=leb(s,i); 
            else: i+=2
            if what==1 and f&1: _,i=leb(s,i)
            if what==2 and f&1: _,i=leb(s,i)
    if kind==10: code=s
    if kind==11:
        count,i=leb(s,0)
        for _ in range(count):
            flag,i=leb(s,i)
            if flag==0:
                assert s[i]==0x41;off,i=leb(s,i+1,True);i+=1
                n,i=leb(s,i);data.append((off&0xffffffff,s[i:i+n]));i+=n
            else: n,i=leb(s,i);i+=n

def read(addr,n):
    for off,d in data:
        if off<=addr and addr+n<=off+len(d): return d[addr-off:addr-off+n]

def location(addr):
    raw=read(addr,16)
    if not raw: return None
    ptr,length,line,col=struct.unpack('<IIII',raw)
    if not (4<=length<=400 and 0<line<20000 and col<2000): return None
    text=read(ptr,length)
    if not text or not text.endswith(b'.rs'): return None
    return text.decode('utf8','replace'),line

count,i=leb(code,0);names={}
for index in range(count):
    n,i=leb(code,i);body=code[i:i+n];i+=n
    found=[]
    for j in range(len(body)-1):
        if body[j]==0x41:
            v,_=leb(body,j+1,True)
            if v>1024:
                hit=location(v)
                if hit: found.append(hit)
    names[imports+index]=found

def short(path):
    parts=[p for p in path.split('/') if p not in ('🦀️.rs','..')]
    return '/'.join(parts[-3:])

def label(f):
    hits=names.get(f) or []
    if not hits: return '?'
    top=collections.Counter(short(p) for p,_ in hits).most_common(1)[0][0]
    return f"{top}:{min(l for p,l in hits if short(p)==top)}"

selves=collections.Counter();inclusive=collections.Counter();total=0
for line in open(sys.argv[2],errors='replace'):
    m_=re.match(r'\[guest-profile\] (\d+) instructions: \| self(.*?)\| inclusive(.*)',line)
    if not m_: continue
    total+=int(m_[1])
    for f,c in re.findall(r'f(\d+)=(\d+)',m_[2]): selves[int(f)]+=int(c)
    for f,c in re.findall(r'f(\d+)=(\d+)',m_[3]): inclusive[int(f)]+=int(c)
rows=int(sys.argv[3]) if len(sys.argv)>3 else 30
print(f"profiled {total}")
print("self:")
for f,c in selves.most_common(rows): print(f"  {c*100//total:3}% f{f} {label(f)}")
print("inclusive:")
for f,c in inclusive.most_common(rows*3):
    if label(f)!='?' and c*100//total<99: print(f"  {c*100//total:3}% f{f} {label(f)}")
