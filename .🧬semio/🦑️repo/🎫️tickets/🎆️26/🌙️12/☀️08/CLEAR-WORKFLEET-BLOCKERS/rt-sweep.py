import os,subprocess,sys,hashlib
from concurrent.futures import ThreadPoolExecutor
out=sys.argv[1];par=int(sys.argv[2]) if len(sys.argv)>2 else 3
only=sys.argv[3:] 
root="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
os.makedirs(out+"/art",exist_ok=True)
env=dict(os.environ,SEMIO_LANGUAGE="en",SEMIO_TEST_ARTIFACT_DIR=out+"/art")
files=[]
for d,_,fs in os.walk(root):
  if "🧪️tests" not in d.split("/")[-1:]+[p for p in d.split("/")] : continue
  if any(x in d for x in ("🧫️","node_modules","🌪️")): continue
  for f in fs:
    if f.endswith(".ts") and not any(x in f for x in ("🌪️","🏁️race","🧬️child","🧬️daemon","🧬️launcher")): files.append(os.path.join(d,f))
files.sort()
if only: files=[f for f in files if any(o in f for o in only)]
def run(f):
  n=hashlib.md5(f.encode()).hexdigest()
  p=subprocess.run(["bun","test","./"+os.path.basename(f)],cwd=os.path.dirname(f),env=env,capture_output=True,text=True,timeout=900)
  open(f"{out}/{n}.log","w").write(p.stdout+p.stderr)
  open(out+"/summary.txt","a").write(f"{p.returncode} {os.path.relpath(f,root)} {n}\n")
with ThreadPoolExecutor(par) as ex: list(ex.map(lambda f:(lambda:run(f))() if True else 0,files))
open(out+"/summary.txt","a").write("finished\n")
