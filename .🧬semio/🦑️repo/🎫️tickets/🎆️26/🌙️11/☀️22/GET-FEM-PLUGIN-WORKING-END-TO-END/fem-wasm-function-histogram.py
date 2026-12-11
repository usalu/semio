import sys,os,collections,hashlib
p=sys.argv[1];f=open(p,'rb');f.read(8)
def leb():
    r=0;s=0
    while True:
        b=f.read(1)[0];r|=(b&127)<<s;s+=7
        if b<128:return r
n=os.path.getsize(p)
while f.tell()<n:
    id=f.read(1)[0];sz=leb();st=f.tell()
    if id==10:break
    f.seek(st+sz)
cnt=leb();sizes=[];h=collections.Counter();hs=collections.Counter()
for i in range(cnt):
    l=leb();b=f.read(l);sizes.append(l)
    d=hashlib.md5(b).digest();h[d]+=1;hs[d]=l
sizes.sort(reverse=True)
tot=sum(sizes);print('funcs',cnt,'total',tot)
print('top10',sizes[:10])
for t in (1000,10000,100000,1000000):print('>',t,sum(1 for s in sizes if s>t),sum(s for s in sizes if s>t))
dup=sum(hs[d]*(c-1) for d,c in h.items());print('dup bytes',dup)
