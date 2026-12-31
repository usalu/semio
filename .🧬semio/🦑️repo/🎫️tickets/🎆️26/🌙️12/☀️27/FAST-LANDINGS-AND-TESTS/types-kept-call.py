#!/usr/bin/env python3
"""⏱️ One compiler call as the light check makes it, with the compiler's own times and the process times. usage: types-kept-call.py <root> <configuration> <label> [option]... ; writes <configuration>.<label>.rows (all diagnostics) and prints one JSON line."""
import json,os,re,resource,subprocess,sys,time
root,config,label=sys.argv[1:4];tsc=os.path.expanduser("~/Documents/semio/node_modules/@typescript/typescript-darwin-arm64/lib/tsc")
env={**os.environ,"NO_COLOR":"1","GOMEMLIMIT":"2300MiB"};start=time.time()
p=subprocess.run(["/usr/bin/time","-l",tsc,"-p",config,"--checkers","1","--extendedDiagnostics",*sys.argv[4:]],cwd=root,capture_output=True,text=True,env=env)
wall=time.time()-start;lines=p.stdout.split("\n");stats={};rows=[]
for l in lines:
    m=re.match(r"^([A-Za-z][A-Za-z /'-]*?):\s+([\d.]+)(s|K)?\s*$",l)
    if m:stats[m[1]]=float(m[2])
    elif l.strip():rows.append(l.replace(os.path.realpath(root)+"/","").replace(root+"/",""))
open(config+"."+label+".rows","w").write("\n".join(rows)+"\n")
t=re.search(r"([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys",p.stderr);peak=re.search(r"(\d+)\s+peak memory footprint",p.stderr)
print(json.dumps({"label":label,"config":os.path.basename(config),"exit":p.returncode,"wall":round(wall,1),"user":float(t[2]),"sys":float(t[3]),"peakMB":int(peak[1])>>20 if peak else None,"errors":sum(1 for r in rows if ": error TS" in r or r.startswith("error TS")),"stats":stats,"load":round(os.getloadavg()[0])}),flush=True)
