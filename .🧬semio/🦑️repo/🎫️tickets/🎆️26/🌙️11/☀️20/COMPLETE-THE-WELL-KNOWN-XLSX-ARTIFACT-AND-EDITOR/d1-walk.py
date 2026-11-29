import re,subprocess,time,sys
base="http://127.0.0.1:6072"
q=[sys.argv[1]];par={};seen=set();bad=[]
while q and len(seen)<6000:
    p=q.pop(0)
    if p in seen or p.startswith("/@vite"): continue
    seen.add(p)
    t=time.time()
    r=subprocess.run(["curl","-s","-m","20","-w","\n%{http_code}",base+p],capture_output=True)
    out=r.stdout.decode("utf8","replace");code=out.rsplit("\n",1)[-1];body=out.rsplit("\n",1)[0]
    dt=time.time()-t
    if code!="200" or dt>5: bad.append((code,round(dt,1),p[:160]))
    for m in re.findall(r'(?:from|import\()\s*"(/[^"]+)"',body):
        q.append(m); par.setdefault(m,p)
print(len(seen),bad[:10])

x=bad[0][2] if bad else None
for k,v in par.items():
    if k.startswith(x[:90]):
        c=v;chain=[]
        while c in par and len(chain)<8: chain.append(c[-110:]);c=par[c]
        print(chain);break
