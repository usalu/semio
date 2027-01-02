"""🚦️ The last look before a group of held deletions is let out: every file of the group still gone on live, named in the deletes of a landing, and on the eight running Macs either absent or of the size of the last sent text (from the store, the journals or git's last text). Ends with 0 only when every Mac answered for every folder and nothing stands against it. Prints each path that stands against it, and the smallest prefixes with their counts. Reads only. A prefix written with :<count> must have exactly that many waiting files. Usage, from the checkout root: python3 -I group-may-go.py <stage whose deletes name them | -> <prefix[:count]…>"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,glob,json,os,subprocess,sys,time
T=glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️*/LOGICAL-CHANGE-SETS-*/deletions-waiting-on-the-hub-2027-01-01.tsv")[0];stage=sys.argv[1];N={q.rstrip("/"):(int(n) if n.isdigit() else None) for q,_,n in (a.partition(":") for a in sys.argv[2:])};pre=list(N)
W=[l.rstrip("\n").split("\t")[1] for l in open(T,encoding="utf8") if "\t" in l][1:];X=[p for p in W if any(p==q or p.startswith(q+"/") for q in pre)];bad=[]
bad+=[(f"{c} files wait where {N[q]} were expected",q) for q in pre for c in [len([p for p in X if p==q or p.startswith(q+"/")])] if N[q] is not None and c!=N[q]];D=set()
for s in ([] if stage=="-" else stage.split(",")):
    d=json.load(open(os.path.expanduser("~/.local/share/semio/"+s+"/stage.json"),encoding="utf8"))["deletes"];D|={q if isinstance(q,str) else q["path"] for q in d}
bad+=[("on live",p) for p in X if os.path.lexists(p)]+[("in no deletes",p) for p in X if D and p not in D]
B="/Users/Shared/semio-store/v1/blobs/";J={};S=set(X)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        try:r=json.loads(l)
        except ValueError:continue
        if r.get("path") in S and r.get("sha256") and r["hlc"]>J.get(r["path"],("",""))[0]:J[r["path"]]=(r["hlc"],r["sha256"])
def size(p):
    h=J.get(p,("",""))[1];f=glob.glob(B+h[:2]+"/"+h+"*") if h else []
    if f:return os.path.getsize(f[0]),"store"
    g=lambda *a:subprocess.run(["git",*a],capture_output=True,text=True).stdout.strip();c=g("log","-1","--diff-filter=D","--format=%H","--",p);n=g("cat-file","-s",c+"^:"+p) if c else "";return (int(n),"git") if n else (None,"none")
Z={p:size(p) for p in X};dirs=sorted({os.path.dirname(p) for p in X});held=collections.Counter()
for m in("m01","m07","m10","m14","m15","m16","m18","m21"):
    for i in range(0,len(dirs),30):
        try:rows=json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+30]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"]
        except Exception:bad.append(("no answer from "+m,dirs[i]));continue
        for w in rows:
            for x in w.get("entries",[]):
                p=w["dir"]+"/"+x[0]
                if p in S:
                    held[m]+=1
                    if Z[p][0]!=x[2]:bad.append((f"own text on {m}, {x[2]} against {Z[p]}, {time.strftime('%d %b %H:%M',time.localtime(x[3]/1000))}",p))
                elif not os.path.lexists(p) and not any(q.startswith(p+"/") for q in S):held["files beside that live lacks"]+=1
print(time.strftime("%T"),len(X),"files | size known from",dict(collections.Counter(v[1] for v in Z.values())),"| on the Macs",dict(held));print(*(f"{len([p for p in X if p==q or p.startswith(q+'/')])} {q}" for q in pre),sep="\n");print(*(f"AGAINST IT: {a}: {p}" for a,p in bad),sep="\n");print("MAY GO" if X and not bad else "NOT YET");sys.exit(bool(bad) or not X)
