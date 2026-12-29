import subprocess,sys,numpy as np
from scipy.ndimage import label
W,H=320,180
pre=["-ss",sys.argv[2],"-t",sys.argv[3]] if len(sys.argv)>3 else []
off=float(sys.argv[2]) if pre else 0
p=subprocess.Popen(["nice","-n","10","ffmpeg","-loglevel","error","-threads","2",*pre,"-i",sys.argv[1],"-vf",f"scale={W}:{H}:flags=area,format=gray","-f","rawvideo","-"],stdout=subprocess.PIPE)
buf=[];i=0;best=None
def core(x): return x[1:-1,1:-1]&x[:-2,1:-1]&x[2:,1:-1]&x[1:-1,:-2]&x[1:-1,2:]
def out(b):
    t=b[1]+off;print(f"{int(t//60):02d}:{t%60:05.2f} t={t:.2f} core {b[0]} white {b[5]} at {b[2]:.2f},{b[3]:.2f} w{b[4]}",flush=True)
while True:
    b=p.stdout.read(W*H)
    if len(b)<W*H: break
    buf.append(np.frombuffer(b,np.uint8).reshape(H,W)[:150].astype(np.int16)); i+=1
    if len(buf)>11: buf.pop(0)
    if len(buf)<11: continue
    m=buf[5]
    hit=None
    for k in (3,5):
        c=core((m-np.maximum(buf[5-k],buf[5+k]))>45)
        if c.sum()<30: continue
        l,q=label(c);z=np.bincount(l.ravel());z[0]=0;c=l==z.argmax();n=int(c.sum())
        if n>=30 and (hit is None or n>hit[0]):
            ys,xs=np.nonzero(c);hit=(n,(i-6)/30,xs.mean()/W,ys.mean()/H,int(xs.max()-xs.min()),int((c&(m[1:-1,1:-1]>190)).sum()))
    if hit and (best is None or hit[1]-best[1]<0.5):
        best=max(best,hit) if best else hit
    elif best and (hit or (i-6)/30-best[1]>=0.5):
        out(best);best=hit
if best: out(best)
print("frames",i)
