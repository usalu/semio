"""🪤️ trap-at-text.py <core.wasm> <out.wasm> <text>: turns every code place that loads the address of a text constant into `unreachable`, so the producer of a typed error shows its stack."""
import sys
def leb(b,i):
    r=s=0
    while True:
        x=b[i]; i+=1; r|=(x&127)<<s; s+=7
        if not x&128: return r,i
def sleb(v):
    o=bytearray()
    while True:
        x=v&127; v>>=7
        if (v==0 and not x&64) or (v==-1 and x&64): o.append(x); return bytes(o)
        o.append(x|128)
b=bytearray(open(sys.argv[1],'rb').read()); text=sys.argv[3].encode(); i=8; code=None; address=[]
while i<len(b):
    k=b[i]; n,j=leb(b,i+1); end=j+n
    if k==10: code=(j,end)
    if k==11:
        c,p=leb(b,j)
        for _ in range(c):
            f,p=leb(b,p)
            at=None
            if f==2: _,p=leb(b,p)
            if f in(0,2):
                assert b[p]==0x41,hex(b[p]); p+=1; r=s=0
                while True:
                    x=b[p]; p+=1; r|=(x&127)<<s; s+=7
                    if not x&128: break
                if x&64: r-=1<<s
                at=r; assert b[p]==0x0b; p+=1
            z,p=leb(b,p); q=b.find(text,p,p+z)
            while q>=0: address.append((at or 0)+q-p); q=b.find(text,q+1,p+z)
            p+=z
    i=end
print('addresses',address,'code',code)
count=0
def padded(v): return bytes((v>>(7*k)&127)|(128 if k<4 else 0) for k in range(5))
for needle in [b'\x41'+form(a) for a in address for form in(sleb,padded)]:
    q=b.find(needle,*code)
    while q>=0:
        b[q:q+len(needle)]=b'\x00'+b'\x01'*(len(needle)-1); count+=1; print('at',q); q=b.find(needle,q+1,code[1])
print('patched',count); open(sys.argv[2],'wb').write(b)
