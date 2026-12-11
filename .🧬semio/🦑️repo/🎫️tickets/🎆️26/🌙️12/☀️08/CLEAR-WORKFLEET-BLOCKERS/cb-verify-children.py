#!/usr/bin/env python3
"""Samples the process table for farm children and classifies each as SEALED (captured loader and implementation digest map to a verified seal in the implementation store; CURRENT when it is the newest seal of its partition), LOADER-ONLY (loader verified, implementation unknown), or LIVE. Usage: cb-verify-children.py [seconds]"""
import glob,hashlib,json,os,re,subprocess,sys,time
root=os.path.dirname(os.path.abspath(__file__))
while not os.path.isdir(os.path.join(root,"🧰️framework")): root=os.path.dirname(root)
store=glob.glob(os.path.join(root,".🧬semio/🦑️repo/⚡️cache/implementation"))[0]
H=lambda b:hashlib.sha256(b).hexdigest()
def seals():
  rows={}
  for f in glob.glob(store+"/*/*.seal.json"):
    d=json.load(open(f));part=os.path.basename(os.path.dirname(f));rows[d["digest"]]=(part,d["loader"],d["createdAtMs"],d["entry"].split("/")[-2])
  newest={}
  for dig,(part,_,t,_) in rows.items(): newest[part]=max(newest.get(part,(0,"")),(t,dig))
  return rows,newest
ROLE=re.compile(r"--semio-role=(graph-farm-worker|walk-farm-child|slice-worker)")
def ps(): return subprocess.run(["ps","-axo","pid=,ppid=,command="],capture_output=True,text=True).stdout.splitlines()
def classify(args,rows,newest):
  m=re.search(r"(?:^|\s)(\S*?([0-9a-f]{64})\.loader\.js)\s+([0-9a-f]{64})",args)
  if not m: return "LIVE","no captured loader in args"
  path,loader,impl=m.group(1),m.group(2),m.group(3)
  files=[path] if os.path.exists(path) else glob.glob(store+"/*/"+loader+".loader.js")
  if not files or H(open(files[0],"rb").read())!=loader: return "LIVE","loader file missing or does not hash to its name"
  row=rows.get(impl)
  if not row or row[1]!=loader: return "LOADER-ONLY","implementation "+impl[:12]+" has no seal naming this loader"
  snap=glob.glob(store+"/"+row[0]+"/"+impl+".json")
  if not snap or H(open(snap[0],"rb").read())!=impl: return "LOADER-ONLY","snapshot does not hash to its digest"
  return "SEALED","partition "+row[0]+" ("+row[3]+") "+impl[:12]+(" CURRENT" if newest[row[0]][1]==impl else " superseded")
def cwd(pid):
  out=subprocess.run(["lsof","-a","-p",pid,"-d","cwd","-Fn"],capture_output=True,text=True).stdout
  return next((l[1:] for l in out.splitlines() if l.startswith("n")),"?")
def env(pid):
  out=subprocess.run(["ps","eww","-o","command=","-p",pid],capture_output=True,text=True).stdout
  return [w[:90] for w in out.split(" ") if re.match(r"SEMIO_(GRAPH_WORKER_SNAPSHOT|WALK_FARM_CHILD)=",w)]
end=time.time()+float(sys.argv[1] if len(sys.argv)>1 else 60);seen={};tally={}
while time.time()<end:
  rows,newest=seals()
  for line in ps():
    pid,ppid,args=line.strip().split(None,2);m=ROLE.search(args)
    if not m or pid in seen or "cb-verify-children" in args: continue
    verdict,why=classify(args,rows,newest);seen[pid]=1;k=(m.group(1),verdict);tally[k]=tally.get(k,0)+1
    print("pid=%s ppid=%s role=%s %s: %s cwd=%s env=%s"%(pid,ppid,m.group(1),verdict,why,cwd(pid),env(pid)),flush=True)
  time.sleep(0.5)
print("tally",{"%s/%s"%k:v for k,v in sorted(tally.items())})
