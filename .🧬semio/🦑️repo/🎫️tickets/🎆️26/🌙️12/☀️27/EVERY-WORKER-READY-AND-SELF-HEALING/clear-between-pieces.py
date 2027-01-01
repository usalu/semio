"""🧺️ Clears rebuildable build partitions on a Mac between two pieces of `play`, by the standing word of the coordinating session (31 December, 22:30 and 22:39; only g1-m07, m10, m22 here): when the Mac is below its limit and its last line in the pool list is not `taken`, a dry run, and right after it the real run of `repository-partitions` only if it would bring the Mac above 13 GiB, counting 55 % of what the dry run offers of `rust` (3.2 of 5.6 GiB came back on g1-m07); a piece starts at 12, and below that gain the warm compiled units are worth more (`play`, 1 January). The fleet's own collector decides what goes; what a process holds stays. After a run the Mac rests 25 minutes, because the room comes back slowly. Below 6 GiB it does nothing: below 4 the collector ends running builds and frees nothing (`emergency-stop-frees-nothing-2027-01-01.md`). Nothing else is touched. Usage: clear-between-pieces.py <hours> <pool list> <g1-m07=16>… [--try]"""
import json,os,re,subprocess,sys,time
A=[x for x in sys.argv[1:] if x!="--try"];TRY="--try" in sys.argv;OK={"g1-m07","g1-m10","g1-m22"};H=os.path.dirname(os.path.abspath(__file__));O="/Users/Shared/semio-store/v1/origins/"
end=time.time()+float(A[0])*3600;L={k:float(v) for k,v in (x.split("=") for x in A[2:]) if k in OK};rest={};say=lambda *a:print(time.strftime("%d. %T"),*a,flush=True)
def free(m):
  try:h=json.load(open(O+m+"/host.json"))
  except(OSError,ValueError):return None
  return h["disk"]["freeBytes"]/2**30 if time.time()-h["atMs"]/1000<300 else None
def state(m):
  s=None
  try:
    for l in open(A[1]):
      try:d=json.loads(l)
      except ValueError:continue
      if m in(d.get("by"),d.get("mac"),d.get("on")):s=d.get("state")
  except OSError:return "unreadable"
  return s
def run(m,real):
  r=subprocess.run([sys.executable,H+"/collect-round.py"]+(["--real"] if real else [])+["--classes=repository-partitions",m],capture_output=True,text=True,timeout=560).stdout
  i=re.findall(r"(goes|stays)\s+([\d.]+) (\w+)",r);return (sum(float(g) for w,g,n in i if w=="goes" and n=="rust") if "total" in r else None),i
say("watching",L,"list",A[1],"now",{m:(state(m),round(free(m) or -1,1)) for m in L})
while time.time()<end:
  for m,limit in L.items():
    f=free(m)
    if f is None or f>=limit or f<6 or time.time()<rest.get(m,0):continue
    if state(m) in("taken","unreadable"):continue
    if TRY:say("would look at",m,round(f,1));rest[m]=time.time()+1500;continue
    try:
      t,i=run(m,False)
      if t is None or f+0.55*t<13:say(m,round(f,1),"GiB free, dry run offers",t,"- nothing done");rest[m]=time.time()+1500;continue
      if state(m)=="taken" or (free(m) or 0)<6:say(m,"a piece began or the room fell below 6 GiB meanwhile, nothing done");continue
      t2,i2=run(m,True);say("CLEARED",m,"free before",round(f,1),"| dry",t,"| real",t2,i2)
    except subprocess.TimeoutExpired:say(m,"no answer, tried again later")
    rest[m]=time.time()+1500
  time.sleep(30)
