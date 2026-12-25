"""🧹️ Drops repeated identical copies inside component-type sections."""
import sys
d=open(sys.argv[1],"rb").read()
def leb(b,k):
    v=s=0
    while True:
        c=b[k];k+=1;v|=(c&127)<<s;s+=7
        if not c&128:return v,k
def enc(v):
    out=b''
    while True:
        c=v&127;v>>=7
        out+=bytes([c|(128 if v else 0)])
        if not v:return out
out=[d[:8]];k=8;log=[]
while k<len(d):
    st=k;t=d[k];l,k2=leb(d,k+1);e=k2+l
    if t==0:
        n,k3=leb(d,k2);name=d[k3:k3+n];body=d[k3+n:e]
        if name.startswith(b'component-type:'):
            starts=[i for i in range(0,len(body)) if body[i:i+4]==b'\0asm' and (i==0 or len(body)%i==0 and body[:i]==body[i:2*i])]
            u=next((i for i in starts if i and body==body[:i]*(len(body)//i)),None)
            log.append(f'{name.decode()} {len(body)} bytes'+(f', {len(body)//u} identical copies of {u}' if u else ', single'))
            if u: p=enc(n)+name+body[:u]; out.append(b'\0'+enc(len(p))+p); k=e; continue
    out.append(d[st:e]);k=e
print("\n".join(log)); open(sys.argv[2],"wb").write(b"".join(out))
