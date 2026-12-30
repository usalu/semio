import os,re,collections,time,sys
R="/Users/ueli/Documents/semio/.cache/f/runs/";C=collections.defaultdict(list);t0=time.time();n=0
D=sorted((d for d in os.listdir(R) if d>="20261226"),reverse=True)
P=re.compile(rb"error: could not compile `([^`]+)` \(([^)]*)\)");F=re.compile(rb"^error(\[E\d+\])?: (?!could not compile|aborting)(.{0,140})",re.M);S=re.compile(rb"share/semio/([\w.-]+-stage)")
for d in D:
  p=R+d+"/output.log"
  try:s=os.path.getsize(p)
  except OSError:continue
  if s<200 or s>60_000_000:continue
  b=open(p,"rb").read();n+=1
  if b"could not compile" not in b:continue
  st=S.search(b[:20000]);e=F.search(b)
  for c,k in set(P.findall(b)):C[(c.decode(),k.decode()[:24])].append((d[:15],st.group(1).decode() if st else "live",(e.group(0).decode("utf8","replace")[:150] if e else "")))
  if time.time()-t0>95:print("stopped at",d);break
print("logs read",n,round(time.time()-t0),"s")
for (c,k),v in sorted(C.items(),key=lambda x:x[1][0][0],reverse=True):print(v[0][0],"x",len(v),c,"|",k,"|",v[0][1][:44],"|",v[0][2][:130])
