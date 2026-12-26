"""📍️ function-at.py <core.wasm> <function index…>: the byte offset of the first instruction of each function, for a breakpoint."""
import sys
def leb(b,i):
    r=s=0
    while True:
        x=b[i]; i+=1; r|=(x&127)<<s; s+=7
        if not x&128: return r,i
b=open(sys.argv[1],'rb').read(); want={int(x) for x in sys.argv[2:]}; i=8; imports=0
while i<len(b):
    k=b[i]; n,j=leb(b,i+1); end=j+n
    if k==2:
        c,p=leb(b,j)
        for _ in range(c):
            for _ in range(2): l,p=leb(b,p); p+=l
            kind=b[p]; p+=1
            if kind==0: imports+=1; _,p=leb(b,p)
            elif kind==1:
                p+=1; f,p=leb(b,p); _,p=leb(b,p)
                if f&1: _,p=leb(b,p)
            elif kind==2:
                f,p=leb(b,p); _,p=leb(b,p)
                if f&1: _,p=leb(b,p)
            elif kind==3: p+=2
            else: raise SystemExit(f'kind {kind}')
    if k==10:
        c,p=leb(b,j)
        for f in range(c):
            l,p=leb(b,p)
            if f+imports in want:
                g,q=leb(b,p)
                for _ in range(g): _,q=leb(b,q); q+=1
                print(f+imports,q)
            p+=l
    i=end
