"""🗜️ Read-only sample of the hub content store: what packing at deflate level 1 would save."""
import os,random,time,zlib,json
root="/Users/ueli/.cache/semio/cas/v1/o"
random.seed(1)
files=[]
for shard in os.listdir(root):
    for e in os.scandir(os.path.join(root,shard)):
        try:
            s=e.stat()
            files.append((e.path,s.st_size,s.st_mtime))
        except FileNotFoundError: pass
total=sum(f[1] for f in files)
for label,pool in (("all",files),("lastHour",[f for f in files if time.time()-f[2]<3600])):
    sample=random.sample(pool,min(1500,len(pool)))
    raw=stored=0; cpu=time.process_time(); packed=0
    for p,_,_ in sample:
        try: data=open(p,"rb").read()
        except OSError: continue
        raw+=len(data); out=len(data)
        if len(data)>=4096:
            c=zlib.compressobj(1,zlib.DEFLATED,-15); n=len(c.compress(data)+c.flush())+12
            if n*100<=len(data)*90: out=n; packed+=1
        stored+=out
    print(json.dumps({"set":label,"objects":len(pool),"poolGiB":round(sum(f[1] for f in pool)/2**30,2),"sample":len(sample),"sampleMiB":round(raw/2**20),"packed":packed,"ratio":round(raw/max(stored,1),2),"cpuSeconds":round(time.process_time()-cpu,1)}))
