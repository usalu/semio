"""🧾️ Moves the records of pool children that are certainly gone from `.cache/f/owner-pool-children` to a sibling folder `owner-pool-children-stale-<time>`: older than one hour (a child lives 30 minutes and has 10 to end) and its process is gone, or the number belongs to a program that `ps` says started at another time. A start time that cannot be read keeps the record. Deletes nothing. usage, from the checkout root: python3 -I stale-pool-children-aside.py [--move]"""
import json,os,re,subprocess,sys,time
D=".cache/f/owner-pool-children/";A=".cache/f/owner-pool-children-stale-"+time.strftime("%Y%m%d%H%M%S")
start={}
for l in subprocess.run(["ps","-axo","pid=,lstart="],capture_output=True,text=True,env={**os.environ,"LC_ALL":"C"}).stdout.splitlines():
    a=l.split(None,1);start[int(a[0])]=re.sub(r"\s+"," ",a[1].strip())
assert len(start)>100
gone=other=kept=0;rows=[]
for f in os.listdir(D):
    if not re.fullmatch(r"\d+\.json",f):continue
    try:r=json.load(open(D+f));old=time.time()-os.path.getmtime(D+f)>3600
    except (OSError,ValueError):kept+=1;continue
    if not old or not isinstance(r.get("startTime"),str):kept+=1
    elif r["pid"] not in start:
        try:os.kill(r["pid"],0);kept+=1
        except ProcessLookupError:gone+=1;rows.append(f)
        except OSError:kept+=1
    elif start[r["pid"]]!=r["startTime"]:other+=1;rows.append(f)
    else:kept+=1
print("process gone",gone,"| number given to another program",other,"| stay",kept)
if "--move" in sys.argv:
    os.mkdir(A)
    for f in rows:os.rename(D+f,A+"/"+f)
    print("moved",len(rows),"to",A,"| left",sorted(os.listdir(D)))
