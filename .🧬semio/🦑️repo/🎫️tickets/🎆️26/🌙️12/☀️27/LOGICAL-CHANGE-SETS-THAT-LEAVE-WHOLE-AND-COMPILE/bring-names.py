"""🪢️ For breaks of half-names.py that are still open: asks machines for the file that lacks the name and for its importers, and says which version has every name. A version is offered only when it keeps every line of live's text or when live's text is its known base; it writes the bytes below ~/.local/share/semio/names-found/ and lands nothing.
Usage: python3 -I bring-names.py <half-names.tsv> [machine,machine…; without: the sender, m16, m21, m10, m18, m15, m07, m03]"""
import base64,collections,concurrent.futures,difflib,hashlib,json,os,sys,time
C=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";OUT=os.path.expanduser("~/.local/share/semio/names-found/");os.makedirs(OUT,exist_ok=True)
A=[sys.argv[0],"2000-01-01 00:00","2000-01-01 00:01"];rows=[l.rstrip("\n").split("\t") for l in open(sys.argv[1],encoding="utf8")];rows=[r for r in rows if r[3]=="open"];given=sys.argv[2].split(",") if len(sys.argv)>2 else None
text=open(C+"/half-names.py",encoding="utf8").read();text=text[:text.index("puts=[(")].replace("for f in glob.glob(S+\"origins/*/segments/*.jsonl\"):","for f in ():");n={"__name__":"n"};argv,sys.argv=sys.argv,A;exec(compile(text,"half-names.py","exec"),n);sys.argv=argv
s=open(C+"/missing-now.py",encoding="utf8").read().rsplit("\nmain()",1)[0];b={"__name__":"m","__file__":C+"/missing-now.py"};exec(compile(s,"m","exec"),b)
want=collections.defaultdict(set)
for r in rows:
    for m in given or ["g1-m16","g1-m21","g1-m10","g1-m18","g1-m15","g1-m07","g1-m03"]:want[m]|={r[5],*r[6].split(" | ")}
with concurrent.futures.ThreadPoolExecutor(2) as pool:got=list(pool.map(lambda x:b["ask"](x[0],sorted(x[1])),want.items()))
V=collections.defaultdict(dict)
for m,rs,e in got:
    if e:print("no full answer",m,e[:80])
    for p,r in rs.items():
        if r.get("base64"):
            t=base64.b64decode(r["base64"]);h=hashlib.sha256(t).hexdigest();assert h==r["sha256"];open(OUT+h,"wb").write(t);V[p].setdefault(h,[]).append(m[3:]+" "+time.strftime("%d-%H:%M",time.localtime(r["mtimeMs"]/1000)))
def show(p,names=()):
    x=open(R+p,encoding="utf8").read() if os.path.isfile(R+p) else "";mine=hashlib.sha256(x.encode()).hexdigest()
    for h,who in V.get(p,{}).items():
        y=open(OUT+h,encoding="utf8").read();d=list(difflib.ndiff(x.splitlines(),y.splitlines()));own=n["own"](y)[0];print("     ","LIVE" if h==mine else "    ",h[:8],who,"+%d -%d lines"%(sum(k[0]=="+" for k in d),sum(k[0]=="-" for k in d)),"HAS "+",".join(z for z in names if z in own) if any(z in own for z in names) else "asks "+",".join(z for z in names if any(z==i for i,_ in n["imports"](y))) if names else "")
for r in rows:
    print(r[0],r[1],r[2],r[4]);print("   target  ",r[5][-90:]);show(r[5],r[4].split(","))
    for p in r[6].split(" | ")[:3]:print("   importer",p[-90:]);show(p,r[4].split(","))
