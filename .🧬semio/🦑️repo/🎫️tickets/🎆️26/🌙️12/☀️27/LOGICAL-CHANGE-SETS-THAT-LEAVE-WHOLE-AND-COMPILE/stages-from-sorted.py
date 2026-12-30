"""📦️ From <m>-sorted (new files and clean joins that passed overlay-halves.ts) one stage per area, and one CHECK stage with all of them for the type check. Groups that name each other stay in one stage: a group lies where most of its files lie. Newer than <hours> on the machine: left out, somebody may be in the middle of it. Lands nothing.
Usage: python3 -I stages-from-sorted.py <m22> [hours=2] [--write]"""
import collections,hashlib,json,os,re,shutil,sys,time
m=sys.argv[1];A=[a for a in sys.argv[2:] if not a.startswith("--")];hours=float(A[0]) if A else 2;L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";W=L+m+"-sorted/";keep=json.load(open(W+"keep.json"))["groups"];rows={r["path"]:r for r in json.load(open(L+m+"-sorted.json"))};sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
kind=lambda p:"rust" if p.endswith((".rs",".toml")) else "script" if re.search(r"\.(ts|tsx|mts|mjs|js)$",p) else "data"
def area(p):
    if "📋️forms" in p:return "forms"
    x=re.match(r"✏️s/🔌️plugins/([^/]+)",p) or re.match(r"🧰️framework/🛍️products/💻️os/🔨️modules/([^/]+)",p) or re.match(r"🧰️framework/🔨️modules/([^/]+)",p)
    return re.sub(r"[^\w-]","",x[1]).replace("_","-") if x else "rest"
young=[p for g in keep for p in g if rows[p]["time"]/1000>time.time()-hours*3600];moved=[p for g in keep for p in g if sha(R+p)!=rows[p]["live"]];S=collections.defaultdict(list);left=[]
for g in keep:
    if any(p in young or p in moved for p in g):left+=g;continue
    S[collections.Counter(map(area,g)).most_common(1)[0][0]]+=g
print(m,"kept",sum(map(len,keep)),"| groups with files younger than",hours,"h:",len(young),"young files,",len(moved),"moved on live since, together left for later",len(left))
def write(name,paths,title):
    D=L+name+"/";shutil.rmtree(D,ignore_errors=True)
    for p in paths:q=D+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copyfile(W+"tree/"+p,q)
    json.dump({"version":1,"id":name[:-6],"lane":"agent","title":title,"after":[],"bases":{p:rows[p]["live"] for p in paths},"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1)
for a,P in sorted(S.items(),key=lambda x:-len(x[1])):
    c=collections.Counter(kind(p)+(" new" if rows[p]["state"]=="new-file" else " join") for p in P);newer=sum(bool(rows[p].get("newer-by")) for p in P);print(f"  {len(P):4} {a}",dict(c),"others wrote since:",newer)
    if "--write" in sys.argv:write(f"{m}-work-{a}-stage",sorted(P),f"Unsent work of g1-{m}: {a}")
if "--write" in sys.argv:write(f"{m}-work-CHECK-stage",sorted(p for P in S.values() for p in P),f"NEVER LAND: all unsent work of g1-{m} together, for the type check")
