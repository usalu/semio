"""🧑‍🤝‍🧑️ For each file code on live names and that is nowhere (🗑️generated/nowhere-on-live.json): which Macs have it, with size and time; running ones first, resting ones marked with (off). Groups by single owner, several owners, nobody. Reads only. Writes 🗑️generated/missing-owners.json. Usage, from the checkout root: python3 -I who-has-the-missing.py"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,concurrent.futures as cf,json,os,subprocess,time
D=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";R=json.load(open(D+"nowhere-on-live.json",encoding="utf8"));X=collections.defaultdict(list)
for k,t,p,n,x,m in R:
    if not t and "\\u" not in x and not os.path.lexists(x):X[x].append(f"{p}:{n}")
dirs=sorted({os.path.dirname(x) for x in X});RUN=("m01","m07","m10","m14","m15","m16","m18","m21");OFF=("m02","m03","m05","m06","m08","m11","m12","m17","m20","m22")
def look(m):
    o={}
    for i in range(0,len(dirs),40):
        for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+40]},ensure_ascii=False)],capture_output=True,text=True,timeout=45).stdout)["result"]["rows"]:
            for e in w.get("entries",[]):o[w["dir"]+"/"+e[0]]=(e[2],e[3]/1000)
    return o
H=collections.defaultdict(dict);silent=[]
with cf.ThreadPoolExecutor(3) as e:
    for m,f in {m:e.submit(look,m) for m in RUN+OFF}.items():
        try:
            for p,v in f.result().items():
                if p in X:H[p][m]=v
        except Exception:silent.append(m)
c=lambda v:f"{v[0]} {time.strftime('%d %b %H:%M:%S',time.localtime(v[1]))}"
for title,ok in(("ONE RUNNING MAC",lambda h:sum(m in RUN for m in h)==1),("SEVERAL RUNNING",lambda h:sum(m in RUN for m in h)>1),("ONLY RESTING",lambda h:h and not any(m in RUN for m in h)),("NOBODY",lambda h:not h)):
    g=[p for p in X if ok(H[p])];print("##",title,len(g))
    for p in g:print("  ",p[-105:],"|",", ".join(m+("" if m in RUN else "(off)")+" "+c(v) for m,v in H[p].items()),"| <-",X[p][0][-60:])
json.dump({p:{"by":X[p],"on":{m:c(v) for m,v in H[p].items()}} for p in X},open(D+"missing-owners.json","w",encoding="utf8"),ensure_ascii=False,indent=0);print("silent",silent,time.strftime("%T"))
