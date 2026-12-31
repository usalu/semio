"""🧳️ Moves half-deleted copies of the sync's code out of the store's search path, on the hub's own disk: only 64-digit folders in v1/bootstrap/code WITHOUT their list `sealed.json`, untouched for two hours, named in no record of any machine and in no pin file. Nothing is deleted; `back` puts all of them back. Usage: dead-code-aside.py (count) | move | back"""
import glob,json,os,re,sys,time
C="/Users/Shared/semio-store/v1/bootstrap/code/";A="/Users/Shared/semio-code-aside-2026-12-30/";M=A+"moved.jsonl"
if sys.argv[1:]==["back"]:
    n=0
    for l in open(M):
        x=json.loads(l)["name"]
        if os.path.exists(A+x) and not os.path.exists(C+x):os.rename(A+x,C+x);n+=1
    print("put back",n);raise SystemExit(0)
names=os.listdir(C);now=time.time();dead={x for x in names if re.fullmatch("[0-9a-f]{64}",x) and not os.path.lexists(C+x+"/sealed.json") and now-os.path.getmtime(C+x)>7200}
named=set()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/*.json")+glob.glob("/Users/Shared/semio-store/v1/*.json")+glob.glob("/Users/Shared/semio-store/v1/bootstrap/*.json"):
    try:named|=dead&set(re.findall("[0-9a-f]{64}",open(f,encoding="utf8",errors="replace").read()))
    except OSError:raise SystemExit("cannot read "+f)
lone=sorted(x for x in names if x.startswith("._") and x[2:] not in set(names) and now-os.lstat(C+x).st_mtime>7200);take=sorted(dead-named);print("dead",len(dead),"named and left",len(named),"to move",len(take),"companion files without a partner",len(lone))
if sys.argv[1:]==["move"]:
    os.makedirs(A,exist_ok=True);assert os.stat(A).st_dev==os.stat(C).st_dev
    with open(M,"a") as log:
        for y in lone:
            if not os.path.lexists(C+y[2:]):log.write(json.dumps({"name":y,"at":int(time.time()*1000)})+"\n");log.flush();os.rename(C+y,A+y)
        for x in take:
            if os.path.lexists(C+x+"/sealed.json"):continue
            for y in (x,"._"+x):
                if os.path.lexists(C+y):log.write(json.dumps({"name":y,"at":int(time.time()*1000)})+"\n");log.flush();os.rename(C+y,A+y)
    print("moved; names left",len(os.listdir(C)),"with list",sum(os.path.exists(C+x+"/sealed.json") for x in os.listdir(C)))
