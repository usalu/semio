from pathlib import Path
import concurrent.futures,json,os,signal,subprocess,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd()
def one(row):
 worker,platform=row;argv=["repo","--lang=en","fleet","run","--on="+worker,"--platform="+platform,"--seconds=15","doctor"];start=time.monotonic();p=subprocess.Popen(argv,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,start_new_session=True)
 try:out,err=p.communicate(timeout=25);timed=False
 except subprocess.TimeoutExpired:
  timed=True;os.killpg(p.pid,signal.SIGTERM)
  try:out,err=p.communicate(timeout=5)
  except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);out,err=p.communicate()
 return {"worker":worker,"platform":platform,"argv":argv,"elapsedSeconds":round(time.monotonic()-start,3),"exit":p.returncode,"outerTimeout":timed,"stdout":out[-8000:],"stderr":err[-8000:]}
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:rows=list(pool.map(one,[("g1-m04","linux-x64"),("g1-m05","win32-x64")]))
(G/"routes/named-doctor-current.json").write_text(json.dumps(rows,indent=2));print(json.dumps(rows))
