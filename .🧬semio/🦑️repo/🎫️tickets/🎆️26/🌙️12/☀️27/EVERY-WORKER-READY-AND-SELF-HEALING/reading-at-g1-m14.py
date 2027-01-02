"""⏱️ One reading around a laying: the service, one file and one folder of the checkout, each asked through the mesh with its seconds. Reads only. Usage: reading-at-g1-m14.py <g1-m14>"""
import json,subprocess,sys,time
m=sys.argv[1];LIVE="/Users/ueli/Documents/semio"
def ask(name,verb,body=None):
  c=["repo","fleet","mesh","call",m,verb,"--json","--language=en"]+([] if body is None else ["--input="+json.dumps(body,ensure_ascii=False)])
  t=time.time()
  try:
    q=subprocess.run(c,capture_output=True,text=True,timeout=90,cwd=LIVE);took=time.time()-t
    i=q.stdout.find("{");v=json.JSONDecoder().raw_decode(q.stdout[i:])[0] if i>=0 else None
  except subprocess.TimeoutExpired:took,v,q=time.time()-t,None,None
  print(time.strftime("%T"),m,name,round(took,1),"s","exit",None if q is None else q.returncode);return v
s=ask("service","service");print(json.dumps(s,ensure_ascii=False)[:900])
f=ask("file","read",{"paths":["package.json"]});print(json.dumps(f,ensure_ascii=False)[:260])
d=ask("folder","listing",{"dirs":["🧰️framework"]});print(json.dumps(d,ensure_ascii=False)[:260])
