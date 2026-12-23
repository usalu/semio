"""👀️ Ends with a finding as soon as a live file equals the older head that the replica preferred over a newer local edit; the edit itself stays in .cache/f/lost."""
import os,json,time,hashlib
R=".cache/f/lost"
def sha(p):
    try: return hashlib.sha256(open(p,"rb").read()).hexdigest()
    except OSError: return ""
while True:
    now=time.time(); found=[]
    for l in open(R+"/stale-writes.jsonl",encoding="utf8"):
        try: o=json.loads(l)
        except ValueError: continue
        if now-o["atMs"]/1000>4*3600 or "/🎫️tickets/" in o["path"] or o["head"]["sha256"]==o["loser"]["sha256"]: continue
        if sha(o["path"])==o["head"]["sha256"]: found.append(o)
    if found:
        for o in found:
            kept=[d for d in os.listdir(R) if os.path.isfile(f"{R}/{d}/.lost.json") and json.load(open(f"{R}/{d}/.lost.json",encoding="utf8"))["sha256"]==o["loser"]["sha256"]]
            print("REVERTED",o["path"],"| kept in",kept,flush=True)
        break
    time.sleep(15)
