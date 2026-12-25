import sys,mmap,collections
def leb(b,k):
    v=s=0
    while True:
        c=b[k];k+=1;v|=(c&127)<<s;s+=7
        if not c&128:return v,k
def core(b,o,e,tag):
    k=o+8;S=collections.OrderedDict();F=I=0;big=[]
    while k<e:
        t=b[k];l,k2=leb(b,k+1);n={0:'custom',1:'type',2:'import',3:'function',4:'table',5:'memory',6:'global',7:'export',8:'start',9:'element',10:'code',11:'data',12:'datacount'}.get(t,t)
        S[n]=S.get(n,0)+l
        if t==3:F=leb(b,k2)[0]
        if t==9:pass
        if t==10:
            c,p=leb(b,k2); h=collections.Counter(); D=collections.Counter(); 
            for _ in range(c):
                z,q=leb(b,p); D[hash(b[q:q+z])]+=1; h['<=32' if z<=32 else '<=128' if z<=128 else '<=512' if z<=512 else '<=4k' if z<=4096 else '>4k']+=z; p=q+z
            print(tag,'bodies',c,'distinct bodies',len(D),'bytes by size',{x:round(y/1e6) for x,y in h.items()})
        k=k2+l
    print(tag,'functions',F,{x:round(y/1e6,1) for x,y in S.items() if y>1e5})
f=open(sys.argv[1],'rb');b=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
if b[4:8]==b'\1\0\0\0': core(b,0,len(b),'core')
else:
    k=8
    while k<len(b):
        t=b[k];l,k2=leb(b,k+1)
        if t==1 and l>1e6: core(b,k2,k2+l,'component core')
        k=k2+l
