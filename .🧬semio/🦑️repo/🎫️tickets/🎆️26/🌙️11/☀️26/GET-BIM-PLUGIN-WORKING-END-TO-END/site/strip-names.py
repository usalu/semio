import sys
def leb(b,i):
    r=s=0
    while 1:
        c=b[i];i+=1;r|=(c&127)<<s;s+=7
        if c<128:return r,i
def enc(n):
    o=bytearray()
    while 1:
        c=n&127;n>>=7
        if n:o.append(c|128)
        else:o.append(c);return bytes(o)
b=memoryview(open(sys.argv[1],'rb').read())
def core(o,e):
    out=[b[o:o+8]];i=o+8
    while i<e:
        t=b[i];n,j=leb(b,i+1)
        drop=False
        if t==0:
            l,k=leb(b,j);drop=bytes(b[k:k+l])==b'name' or bytes(b[k:k+l]).startswith(b'.debug')
        if not drop: out.append(b[i:j+n])
        i=j+n
    return b''.join(out)
out=[b[:8]];i=8
while i<len(b):
    t=b[i];n,j=leb(b,i+1)
    if t==1: m=core(j,j+n);out+= [b'\x01',enc(len(m)),m]
    else: out.append(b[i:j+n])
    i=j+n
open(sys.argv[2],'wb').write(b''.join(out))
