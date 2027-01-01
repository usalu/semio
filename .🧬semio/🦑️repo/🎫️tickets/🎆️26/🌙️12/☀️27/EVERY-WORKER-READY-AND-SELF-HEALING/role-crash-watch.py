"""🔁 Tells when the roles of a Mac crash in a loop, wait for the sync or run from a sealed copy, and when that ends. A note of waiting older than 30 minutes is a leftover and does not count. Reads the published records only. Usage: role-crash-watch.py <hours> <g1-m21>… [--once]"""
import json,os,sys,time
once="--once" in sys.argv;sys.argv=[x for x in sys.argv if x!="--once"];said=False
end=time.time()+float(sys.argv[1])*3600;last={}
def read(p):
  try:return json.load(open(p))
  except(OSError,ValueError):return None
while time.time()<end:
  for m in sys.argv[2:]:
    d=f'/Users/Shared/semio-store/v1/origins/{m}/';c=read(d+'sidecar-crashes.json');r=read(d+'ready.json')
    if c is None or r is None:continue
    now={'loops':sorted(x.get('role','?') for x in c.get('loops',[])),'waiting for the sync':sorted(x[20:-5] for x in os.listdir(d) if x.startswith('sidecar-catching-up-') and x.endswith('.json') and time.time()-os.path.getmtime(d+x)<1800),'sealed copy':bool(r.get('fallback'))}
    if last.get(m)!=now:
      if m in last or any(now.values()):print(time.strftime("%T"),m,now,flush=True);said=True
      last[m]=now
  if once and said:break
  time.sleep(20)
print(time.strftime('%T'),'watch over')
