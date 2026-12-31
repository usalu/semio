"""🔎️ What the journals and git's history know of the texts a machine never sent: for each path of <machine>-waiting-texts/index.tsv (or, with --reasons, of the new paths in <machine>-reasons.json) whether any journal names it (last action, machine, time), whether git ever had it and when it was removed there, whether git had this very text, and whether live holds the same text elsewhere. Reads only. Usage: python3 -I never-sent-origin.py <m18> [--reasons]"""
import collections,glob,hashlib,json,os,subprocess,sys,time
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false",GIT_OPTIONAL_LOCKS="0")
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/"
X={p:("","","","",p) for k,v in json.load(open(L+m+"-reasons.json")).items() if k.startswith("R1") for p in v} if "--reasons" in sys.argv else {l.split("\t")[4]:l.split("\t") for l in open(L+m+"-waiting-texts/index.tsv",encoding="utf8").read().splitlines()};last={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in X:
            e=json.loads(l);k=e.get("hlc","");
            if p not in last or k>last[p][0]:last[p]=(k,e.get("kind") or e.get("op") or ("write" if e.get("sha256") else "delete"),f.split("/")[-3])
g=lambda *a,i=None:subprocess.run(["git","--literal-pathspecs","-C",R,"-c","core.quotepath=false",*a],input=i,capture_output=True,text=True,timeout=280).stdout
out=g("log","--all","--no-renames","--format=@%cd","--date=format:%d.%m. %H:%M","--name-status","-n","4000","--",*X);seen=collections.defaultdict(list);at=""
for l in out.splitlines():
    if l.startswith("@"):at=l[1:]
    elif "\t" in l:s,p=l.split("\t",1);seen[p].append((s,at))
C=collections.Counter()
for p,(h,n,t,k,_) in X.items():
    j=last.get(p);v=seen.get(p,[])
    w=("journal "+j[1]+" by "+j[2]+" "+time.strftime("%d %H:%M",time.localtime(int(j[0].split("-")[0])/1000)) if j else "never in a journal")+" | "+("git: "+v[0][0]+" "+v[0][1]+f" ({len(v)} rows)" if v else "never in git")
    C[("ticket" if "🎫️tickets/" in p else "code",bool(j),v[0][0] if v else "-",os.path.lexists(R+p))]+=1;print(t,w,"|",p[-90:])
print("kind, in a journal, newest row in git, on live now:",dict(C))
