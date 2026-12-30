"""🔎️ Ten random halves of the running 🧩️half-sets, judged by other code: the put is taken from the journals, its named files by half-sets.py's own reader, and each missing file must have no publication before the put and none within the minute after it. Prints the summary and each case. Usage: python3 -I half-sets-check.py [number=10]"""
import collections,glob,json,os,random,re,statistics as st,sys
C=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";O="/Users/Shared/semio-store/v1/origins/";src=open(C+"/half-sets.py",encoding="utf8").read().rsplit("\nmain()",1)[0];h={"__name__":"h"};exec(compile(src,"h","exec"),h)
W=[json.loads(l) for l in open(R+"🗑️generated/half-sets/g1-server.jsonl",encoding="utf8")];half=[w for w in W if w["state"]=="half"];end={(w["path"]):w for w in W if w["state"] in("whole","removed")};n=int(sys.argv[1]) if len(sys.argv)>1 else 10;T=random.sample(half,min(n,len(half)))
last=[end[w["path"]]["seconds"] for w in half if w["path"] in end];told=[w for w in half if w["path"] not in end or end[w["path"]]["seconds"]>=300]
print("halves",len(half),"by",collections.Counter(w["sender"] for w in half).most_common(),"where",collections.Counter(w["where"] for w in half).most_common(),"| ended",len(last),"middle",st.median(last) if last else "-","s longest",max(last) if last else "-","| would have told",len(told),"halves,",len({w["sender"] for w in told}),"machines")
P={m for w in T for m in w["missing"]}|{w["path"] for w in T};J=collections.defaultdict(list)
for f in glob.glob(O+"*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"')
        if l[i+8:l.find('"',i+8)] in P:e=json.loads(l);J[e["path"]].append((e["hlc"],e["operation"],e.get("sha256")))
right=0
for w in T:
    put=next((x for x in J[w["path"]] if x[0]==w["hlc"]),None);text=h["blob"](put[2]) if put else None;names=set(h["names"](w["path"],text)) if text else set();bad=[]
    for m in w["missing"]:
        before=[x for x in sorted(J[m]) if x[0]<w["hlc"]];soon=[x for x in J[m] if w["hlc"]<=x[0] and int(x[0][:13])<=int(w["hlc"][:13])+60000 and x[1]=="put"]
        if m not in names:bad.append("not named by the other reader: "+m[-60:])
        elif before and before[-1][1]=="put":bad.append("was published before: "+m[-60:])
        elif soon:bad.append("came within the minute: "+m[-60:])
    right+=not bad;print("RIGHT" if not bad else "WRONG",w["sender"],w["where"],w["path"][-80:],"->",[m[-50:] for m in w["missing"][:3]],bad[:2])
print(right,"of",len(T),"right")
