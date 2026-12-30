"""📈️ Smallest, middle and largest load and processor use of this hub in given spans, from its own metric rings. Usage: hub-load-of.py HH:MM:SS,seconds…   (end of the span, length)"""
import glob,math,os,struct,sys,time
D=os.path.expanduser('~/Library/Caches/semio/host-capacity/metrics/');rows=[]
for k in(0,1,2,3):
    b=open(D+f't{k}.ring','rb').read();v,ms,n,c,nb,size,off=struct.unpack_from('<7I',b,4);names=b[64:64+nb].decode().split('\n');assert size==16+36*c and len(names)>=c,(k,size,c,len(names))
    R=[]
    for i in range((len(b)-off)//size):
        s=struct.unpack_from('<q',b,off+i*size)[0]
        if s<=0: continue
        g=lambda x:struct.unpack_from('<4d',b,off+i*size+12+36*names.index(x));R.append((s/1000,g('host.cpu.load'),g('host.cpu.busy'),g('host.memory.available')))
    R.sort();print(f't{k}',ms,'ms',len(R),'rows',time.strftime('%d %H:%M:%S',time.localtime(R[0][0])),'to',time.strftime('%d %H:%M:%S',time.localtime(R[-1][0])),'last load',R[-1][1]);rows.append(R)
for a in sys.argv[1:]:
    h,d=a.split(',');x=time.localtime();e=time.mktime((x.tm_year,x.tm_mon,x.tm_mday,*map(int,h.split(':')),0,0,-1));s=e-float(d)
    for R in rows:
        if R[0][0]<=s:
            I=[r for r in R if s<=r[0]<e]
            if I: print(h,d,'load min',round(min(r[1][0] for r in I),1),'middle',round(sorted(r[1][3] for r in I)[len(I)//2],1),'max',round(max(r[1][1] for r in I),1),'| cpu middle',round(sorted(r[2][3] for r in I)[len(I)//2],1),'rows',len(I))
            break
    else: print(h,d,'not covered')
