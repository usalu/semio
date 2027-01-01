"""functions of a wasm rlib: size name per line"""
import sys;sys.path.insert(0,sys.argv[1])
from heads import members
def leb(d,o):
    r=s=0
    while 1:
        b=d[o];o+=1;r|=(b&127)<<s;s+=7
        if b<128:return r,o
def funcs(d):
    o=8;imp=0;code=[];syms=[];impn=[]
    sec={}
    while o<len(d):
        i=d[o];n,b=leb(d,o+1);o=b+n
        if i==2:
            c,p=leb(d,b)
            for _ in range(c):
                l,p=leb(d,p);p+=l;l,p=leb(d,p);p+=l;k=d[p];p+=1
                if k==0:_,p=leb(d,p);imp+=1
                elif k==1:
                    p+=1;f=d[p];p+=1;_,p=leb(d,p)
                    if f&1:_,p=leb(d,p)
                elif k==2:
                    f=d[p];p+=1;_,p=leb(d,p)
                    if f&1:_,p=leb(d,p)
                elif k==3:p+=2
                elif k==4:p+=1;_,p=leb(d,p)
        elif i==10:
            c,p=leb(d,b)
            for _ in range(c):l,q=leb(d,p);code.append(q-p+l);p=q+l
        elif i==0:
            l,p=leb(d,b);nm=d[p:p+l];p+=l
            sec[nm]=sec.get(nm,0)+n
            if nm==b"linking":
                _,p=leb(d,p)
                while p<o:
                    t=d[p];l,p=leb(d,p+1);e=p+l
                    if t==8:
                        c,q=leb(d,p)
                        for _ in range(c):
                            k=d[q];f,q=leb(d,q+1)
                            if k in(0,2,4,5):
                                x,q=leb(d,q)
                                if not f&0x10 or f&0x40:
                                    l,q=leb(d,q);s=d[q:q+l];q+=l
                                    if k==0 and not f&0x10:syms.append((x,s,f))
                            elif k==1:
                                l,q=leb(d,q);q+=l
                                if not f&0x10:_,q=leb(d,q);_,q=leb(d,q);_,q=leb(d,q)
                            elif k==3:_,q=leb(d,q)
                    p=e
            continue
        if i!=0:sec[i]=sec.get(i,0)+n
    return imp,code,syms,sec
if __name__=="__main__":
    d=open(sys.argv[2],"rb").read();tot={}
    out=open(sys.argv[3],"w")
    for n,b,s in members(d):
        m=d[b:b+s]
        if m[:4]!=b"\0asm":print("other",n,s);continue
        imp,code,syms,sec=funcs(m);print(n[-28:],s,"code",sum(code),"functions",len(code),{(k.decode() if isinstance(k,bytes) else k):v for k,v in sec.items() if v>200000},file=sys.stderr if 0 else sys.stdout)
        seen=set()
        for x,nm,f in syms:
            if x-imp not in seen and 0<=x-imp<len(code):seen.add(x-imp);out.write(f"{code[x-imp]} {nm.decode()}\n")
