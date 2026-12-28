"""Rust files that live code published in the last days declares (`#[path = "…"]` at the top level of a file) but live lacks, and in which of the hub's saved copies of worker files they lie. Reads the journals and live. Argument: days back."""
import glob,json,os,re,sys,time
root="/Users/ueli/Documents/semio/";since=time.time()-86400*float(sys.argv[1]);F={}
for s in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in s or os.path.getmtime(s)<since: continue
    for l in open(s,encoding="utf-8",errors="replace"):
        if '.rs"' not in l or '"put"' not in l: continue
        try: j=json.loads(l)
        except ValueError: continue
        t=int(j["hlc"].split("-")[0])/1000
        if t>=since and j["path"].endswith(".rs") and not j["path"].startswith(".🧬semio") and t>F.get(j["path"],(0,))[0]: F[j["path"]]=(t,s.split("/")[6])
S=os.path.expanduser("~/.local/share/semio/");trees=glob.glob(S+"*unpublished*/tree*")+glob.glob(S+"lost-all-2026-12-26/*/tree");n=skipped=0;out=[]
for f in F:
    try: L=open(root+f,encoding="utf-8",errors="replace").read().split("\n")
    except OSError: continue
    depth=0
    for i,x in enumerate(L):
        m=re.match(r'\s*#\[path = "([^"]+\.rs)"\]',x)
        if m:
            n+=1;p=os.path.normpath(os.path.join(os.path.dirname(f),m[1]))
            if not os.path.exists(root+p):
                if depth>0: skipped+=1
                else: out.append((any("cfg(test)" in y for y in L[max(0,i-2):i+3]),p,f,i+1))
        y=re.sub(r'"(?:\\.|[^"\\])*"|//.*$|\'[{}]\'',"",x);depth+=y.count("{")-y.count("}")
print("files",len(F),"declarations",n,"missing on live",len(out),"inside inline modules, not judged",skipped)
for test,p,f,i in sorted(out):
    print("tests " if test else "BUILD ",p,"\n        declared by",f.split("/")[-2]+"/"+f.split("/")[-1],"line",i,"last from",F[f][1],time.strftime("%d %b %H:%M",time.localtime(F[f][0])),"| saved from",sorted({x[len(S):].replace("lost-all-2026-12-26/g1-","").split("-unpub")[0] for x in trees if os.path.exists(x+"/"+p)}) or "nowhere")
