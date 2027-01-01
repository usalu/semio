#!/usr/bin/env python3
"""🚧️ Stops a silent Mac before it sends: when the sync of a named machine is a NEW process (new process number in `memory.json` AND new start time in `activity.json`, both seen twice), it gives that machine alone `sync-off`, once. Standing word of the coordinating session, 31 December, about 22:43, until 1 January 12:00. A changed start time alone, an old record or a machine asleep does nothing; one whose sync is off already is only named. Never `sync-on`, never another machine. `unsealed-guard.py` stays the second line: it acts at the first entry sent. Usage: restart-guard.py <hours> --machines a,b [--store <origins>] [--mesh <command>] [--every <seconds>]"""
import json,os,subprocess,sys,time
A=sys.argv;opt=lambda n,d:A[A.index(n)+1] if n in A else d
ALLOWED={"g1-m02","g1-m06","g1-m12","g1-m17","g1-m20","g1-m22"};S=opt("--store","/Users/Shared/semio-store/v1/origins").rstrip("/")+"/";MESH=opt("--mesh",os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.sh"));EVERY=float(opt("--every","5"))
W=[m for m in opt("--machines",",".join(sorted(ALLOWED))).split(",") if m in ALLOWED];say=lambda *a:print(time.strftime("%d. %T"),*a,flush=True)
def look(m):
  try:b=json.load(open(S+m+"/activity.json"));h=json.load(open(S+m+"/memory.json"))
  except(OSError,ValueError):return None
  pid=next((r["pid"] for r in h.get("others",[]) if str(r.get("command","")).startswith("role replica")),None)
  return b.get("startedMs"),pid,b.get("wallMs"),b.get("stage")
first={};seen={};named=set();off=set();end=time.time()+float(A[1])*3600
while time.time()<end and len(off)<len(W):
  for m in W:
    if m in off:continue
    x=look(m)
    if x is None or x[0] is None:continue
    if m not in first or first[m][1] is None and x[0]==first[m][0] and x[1] is not None:
      if first.get(m)!=x[:2]:first[m]=x[:2];say("guarding",m,"process",x[1],"since",time.strftime("%d. %T",time.localtime(x[0]/1000)))
      continue
    if x[0]==first[m][0]:seen.pop(m,None);continue
    if (m,x[0]) not in named:named.add((m,x[0]));say("RING",m,"new start time",time.strftime("%d. %T",time.localtime(x[0]/1000)),"stage",x[3])
    if x[3]=="sync-paused":say(m,"its sync is off already, nothing done");first[m]=x[:2];continue
    if x[1] is None or x[1]==first[m][1]:continue
    if seen.get(m,(None,))[0]!=x[:2]:seen[m]=(x[:2],x[2]);continue
    if seen[m][1]==x[2]:continue
    began=time.time();off.add(m)
    try:r=subprocess.run([MESH,"call",m,"sync-off"],stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60);say("RING sync-off",m,"process",first[m][1],"->",x[1],"exit",r.returncode,"after",round(time.time()-began,1),"s:",(r.stdout.strip().split("\n")[-1] or r.stderr)[:200])
    except(OSError,subprocess.TimeoutExpired) as e:off.discard(m);say("RING SYNC-OFF FAILED, trying again",m,repr(e)[:160])
  time.sleep(EVERY)
say("guard over; switched off:",sorted(off) or "none")
