import sys,mmap,re
def leb(m,p):
    r=s=0
    while True:
        b=m[p];p+=1;r|=(b&127)<<s;s+=7
        if b<128:return r,p
def sleb(m,p):
    r=s=0
    while True:
        b=m[p];p+=1;r|=(b&127)<<s;s+=7
        if b<128:
            if b&64:r-=1<<s
            return r,p
def parse(path):
    f=open(path,'rb');m=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
    p=8;imports=0;code=None;names={};globals_=[]
    while p<len(m):
        sid=m[p];p+=1;size,p=leb(m,p);end=p+size
        if sid==2:
            n,q=leb(m,p)
            for _ in range(n):
                for _ in range(2):
                    l,q=leb(m,q);q+=l
                k=m[q];q+=1
                if k==0:_,q=leb(m,q);imports+=1
                elif k==1:
                    q+=1;fl=m[q];q+=1;_,q=leb(m,q)
                    if fl&1:_,q=leb(m,q)
                elif k==2:
                    fl=m[q];q+=1;_,q=leb(m,q)
                    if fl&1:_,q=leb(m,q)
                elif k==3:q+=2
        elif sid==10:
            n,q=leb(m,p);code=[]
            for _ in range(n):
                l,q=leb(m,q);code.append((q,q+l));q+=l
        elif sid==0:
            l,q=leb(m,p);nm=m[q:q+l].decode();q+=l
            if nm=='name':
                while q<end:
                    sub=m[q];q+=1;sl,q=leb(m,q);e=q+sl
                    if sub==1:
                        c,r=leb(m,q)
                        for _ in range(c):
                            i,r=leb(m,r);l,r=leb(m,r);names[i]=m[r:r+l].decode('utf-8','replace');r+=l
                    q=e
        p=end
    return m,imports,code,names
def frame(m,start,end):
    q=start;n,q=leb(m,q)
    for _ in range(n):_,q=leb(m,q);q+=1
    lim=min(q+200,end);at=q
    while at<lim:
        at=m.find(b'\x23',at,lim)
        if at<0:return 0
        index,r=leb(m,at+1)
        if index==0 and m[r]==0x41:
            v,r2=sleb(m,r+1)
            if v>0 and m[r2]==0x6b:return v
        at+=1
    return 0
if __name__=="__main__":
    m,imports,code,names=parse(sys.argv[1])
    stack=[(int(a),int(b,16)) for a,b in (t.split(':') for t in sys.argv[2:])]
    total=0;bad=0
    for i,(fn,off) in enumerate(stack):
        s,e=code[fn-imports] if 0<=fn-imports<len(code) else (0,0)
        ok=s<=off<e
        if not ok:bad+=1;continue
        fr=frame(m,s,e);total+=fr
        if i<6 or fr>100000:print(i,fn,hex(off),"frame",fr,"size",e-s,"at+",off-s,names.get(fn,'')[:150])
    print("imports",imports,"funcs",len(code),"names",len(names),"mismatched",bad,"of",len(stack),"total stack bytes",total)
