"""🕳️ Every file that a source changed on live in the last <hours> names and live lacks: who sent the source, since when, and in which unlanded stage the file stands. Reads journals and live only; comments do not count (half-sets.py), nor text inside tests that only looks like an import, nor build scripts of Cargo. Usage: python3 -I live-lacks.py [hours=48]"""
import collections,glob,json,os,re,sys,time
C=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/";h={"__name__":"h"};exec(compile(open(C+"/half-sets.py",encoding="utf8").read().rsplit("\nmain()",1)[0],"h","exec"),h);since=time.time()-3600*float(sys.argv[1] if len(sys.argv)>1 else 48);S={}
for f in glob.glob(O+"*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)<since:continue
    m=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)];w=l[l.find('"hlc":"')+7:][:13]
        if re.search(r"(\.(ts|tsx|mts|mjs|js|rs)|(^|/)Cargo\.toml)$",p) and not h["SKIP"].search(p) and w.isdigit() and int(w)/1000>since and (p not in S or S[p][0]<int(w)):S[p]=(int(w),m)
stage={}
for f in glob.glob(L+"*-stage/stage.json"):
    if not glob.glob(os.path.dirname(f)+"-rollback-*"):
        try:
            for p,b in json.load(open(f))["bases"].items():
                if b is None:stage.setdefault(p,[]).append(os.path.basename(os.path.dirname(f)))
        except(ValueError,KeyError,AttributeError):pass
M=collections.defaultdict(list)
for p,(w,m) in S.items():
    try:t=open(R+p,encoding="utf8").read()
    except(OSError,UnicodeDecodeError):continue
    for n in h["names"](p,t):
        e=n.split("/")[-1];f="/".join(n.split("/")[-2:])
        if p.endswith("Cargo.toml") and n.endswith(".rs"):continue
        if not p.endswith((".rs",".toml")) and not re.search(r"""^\s*(?:import|export|}\s*from)\b[^`]*["'][^"'\n]*"""+re.escape(e)+r"""["'][^"'`]*$""",t,re.M):continue
        if not n.startswith("..") and "$" not in n and not h["SKIP"].search(n) and not os.path.lexists(R+n):M[n].append((w,m,p))
json.dump({n:sorted(v)[0] for n,v in M.items()},open(C+"/🗑️generated/live-lacks.json","w"),ensure_ascii=False)
print("sources looked at",len(S),"| missing files",len(M),collections.Counter("test" if all(re.search(r"🧪️|test",x[2]) for x in v) else "code" for v in M.values()))
for n,v in sorted(M.items(),key=lambda x:min(x[1])):w,m,p=min(v);print(time.strftime("%d %H:%M",time.localtime(w/1000)),m,"TEST" if re.search(r"🧪️|test",p) else "CODE",n[-85:],"<-",p[-55:],stage.get(n,[])[:2])
