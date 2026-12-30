"""📉️ Free disk of a machine over time, from its metric rings in the store (`metrics/t*.ring`, series `host.disk.free`). Usage: disk-curve.py <m08> [t4|t3|t2|t1] [rows]"""
import struct,sys,time
m=sys.argv[1];t=sys.argv[2] if len(sys.argv)>2 else 't3';n=int(sys.argv[3]) if len(sys.argv)>3 else 40
b=open(f'/Users/Shared/semio-store/v1/origins/g1-{m}/metrics/{t}.ring','rb').read();v,step,slots,k,tl,sb,off=struct.unpack_from('<7I',b,4);N=b[64:64+tl].decode().split('\n');i=N.index('host.disk.free');R=[]
for s in range(slots):
    a=off+s*sb;at=struct.unpack_from('<Q',b,a)[0]
    if at:
        c,mi,ma,su,la=struct.unpack_from('<Idddd',b,a+8+i*36)
        if c: R.append((at,mi,ma,la))
F=sys.argv[4:6]
if F: R=[r for r in R if F[0]<=time.strftime('%d.%H:%M',time.localtime(r[0]/1000))<=F[1]]
R.sort();print(m,t,'step',step/60000,'min,',len(R),'rows');q=max(1,len(R)//n) if len(R)>n else 1
for r in R[::q]+([R[-1]] if (len(R)-1)%q else []): u=1024 if r[3]<1e7 else 2**30;print(time.strftime('%d. %H:%M',time.localtime(r[0]/1000)),*(round(x/u,1) for x in r[1:]))
