"""Reads the metric rings of a machine from the store (layout: process/build/metrics/schema, `Ring`). `rows(origin, tier)` gives {start ms: {metric: (count, min, max, mean, last)}}. As a program: gaps of the minute ring of all machines, a sign that a machine or its sampler stood still."""
import os,struct,sys,time
O="/Users/Shared/semio-store/v1/origins/"
def rows(origin,tier):
    b=open(f"{O}{origin}/metrics/{tier}.ring","rb").read();magic,ver,_,bucket,count,metrics,idlen,row,off=struct.unpack_from("<4sHHIIIIII",b);assert magic==b"SMRG" and ver==1
    ids=b[64:64+idlen].decode().split("\n");out={}
    for i in range(count):
        at=off+i*row
        if at+row>len(b): break
        s,=struct.unpack_from("<Q",b,at);t,=struct.unpack_from("<Q",b,at+row-8)
        if s and s==t and s//bucket%count==i: out[s]={n:(c,lo,hi,su/c,la) for n,(c,lo,hi,su,la) in ((n,struct.unpack_from("<Idddd",b,at+8+36*k)) for k,n in enumerate(ids)) if c}
    return out
if __name__=="__main__":
    h=lambda ms:time.strftime("%d. %H:%M",time.localtime(ms/1000))
    for m in sorted(x for x in os.listdir(O) if x.startswith("g1-")):
        try: r=sorted(rows(m,"t2"))
        except Exception as e: print(m,type(e).__name__,e);continue
        print(m,len(r),"rows, newest",h(r[-1]) if r else None,"gaps",[(h(a),h(b),round((b-a)/6e4)) for a,b in zip(r,r[1:]) if b-a>120000][-8:])
