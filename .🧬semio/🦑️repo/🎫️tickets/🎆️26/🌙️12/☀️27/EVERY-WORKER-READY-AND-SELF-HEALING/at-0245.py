"""🌙️ At 02:45 on 2 January: has any healer ordered something for g1-m21 (or another silent Mac) since the evening, and do the pauses still stand? Reads the store only."""
import glob,json,os,time
u=time.mktime((2027,1,2,2,45,0,0,0,-1))
while time.time()<u:time.sleep(min(60,max(1,u-time.time())))
S="/Users/Shared/semio-store/v1/";since=time.mktime((2027,1,1,21,30,0,0,0,-1));new=[]
for f in glob.glob(S+"origins/g1-m*/*.json"):
    n=os.path.basename(f)
    if n in("supervisor-restart.json","supervisor-outcome.json","rebaseline.json","restart.json","adopt-store.json") and os.path.getmtime(f)>since:new.append((f.split("/")[-2],n,time.strftime("%T",time.localtime(os.path.getmtime(f))),open(f).read()[:200]))
P={os.path.basename(f)[:-5]:json.load(open(f)) for f in glob.glob(S+"fleet/heal/leases/g1-m*.json")};left=[m for m,x in P.items() if x.get("holder")!="paused-by-the-user" or x.get("untilMs",0)/1000<time.time()]
a=json.load(open(S+"origins/g1-m21/activity.json"));print(time.strftime("%d. %T"),"orders since 21:30:",new or "none","| pauses",len(P),"not standing",left or "none","| g1-m21 last sign",time.strftime("%d. %T",time.localtime(a["wallMs"]/1000)),"sync since",time.strftime("%d.%m. %T",time.localtime(a["startedMs"]/1000)))
