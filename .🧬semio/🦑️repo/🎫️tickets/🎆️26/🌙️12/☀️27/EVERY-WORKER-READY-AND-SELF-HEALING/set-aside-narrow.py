"""🔬️ Narrows group D of set-aside-sort.py. A lacking line is found again when, without any white space, it stands in that Mac's file of today or on live (a formatter broke or joined lines), or when it stands in another file of live in the same area (the folder of the plugin, of the module or of the ticket: split or moved), as a whole line; files above 4 MiB are not looked at. Each file is read once. Lines without eight letters or digits say nothing and are left out. What remains is `D`; `D moved` has every line elsewhere in its area; `D small` lacks at most two lines; `D file gone` has no file there today. Looks only below the areas of the paths, one after the other. Usage: set-aside-narrow.py <sorted-D.tsv> <judged.json> <out.tsv>"""
import collections,hashlib,json,os,re,subprocess,sys,time
sys.argv[1:]=[os.path.abspath(a) for a in sys.argv[1:]];os.chdir("/Users/ueli/Documents/semio");L=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/";GIT=["git","--no-optional-locks","-c","core.fsmonitor=false","-c","core.quotepath=false"]
import importlib.util as u
R=[l.rstrip("\n").split("\t") for l in open(sys.argv[1],encoding="utf8")][1:];P={r[7] for r in R}
rd=lambda p:open(p,"rb").read().decode("utf8","replace") if os.path.isfile(p) else None;flat=lambda s:re.sub(r"\s+","",s);say=re.compile(r"[^\W_]",re.U)
def area(p):
    q=p.split("/")
    if q[0]=="✏️s":n=3
    elif q[0]==".🧬semio":n=7
    elif q[0]=="🧰️framework" and q[1]=="🛍️products":n=6 if len(q)>7 else 4
    elif q[0]=="🧰️framework":n=3
    else:n=2
    return "/".join(q[:min(n,len(q)-1)])
import glob
V=collections.defaultdict(set)
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P:
            j=l.find('"sha256":"')
            if j>0:V[p].add(l[j+10:j+74])
W=[]
for r in R:
    m,p=r[0],r[7];own=rd(L+"set-aside-secured/"+m+"/"+r[3]);now=rd(L+"set-aside-now/"+m+"/"+hashlib.sha256(p.encode()).hexdigest());known=[x for x in [rd(p),now]+[rd(B+"blobs/"+h[:2]+"/"+h) for h in V[p]] if x];F=[flat(x) for x in known]
    miss=sorted({s for s in (l.strip() for l in own.split("\n")) if len(say.findall(s))>=8 and not any(flat(s).rstrip(",;") in f for f in F)});W.append([r,miss,now is None])
by=collections.defaultdict(set)
for r,miss,_ in W:by[area(r[7])].update(miss)
found=collections.defaultdict(set)
for a,pat in sorted(by.items()):
    if not pat or not a:continue
    names=[n for n in subprocess.run(GIT+["ls-files","-z","--",":(literal)"+a],capture_output=True).stdout.decode("utf8","replace").split("\0") if n]
    for n in names:
        try:
            if os.path.getsize(n)>4<<20:continue
            b=open(n,"rb").read()
        except OSError:continue
        if b"\0" in b[:8000]:continue
        found[a]|=pat.intersection(x.strip() for x in b.decode("utf8","replace").split("\n"))
        time.sleep(0.001)
C=collections.Counter();out=[]
for r,miss,gone in W:
    rest=[s for s in miss if s not in found[area(r[7])]];g="A formatted only" if not miss else "D moved" if not rest else "D file gone" if gone else "D small" if len(rest)<3 else "D";C[(r[0],g)]+=1;out.append([g,r[0],len(rest),r[2],r[3],"secured",r[5],r[6],r[7]," ⏎ ".join(s[:110].replace("\t"," ") for s in rest[:5])])
out.sort(key=lambda o:(o[1],{"D":0,"D file gone":1,"D small":2,"D moved":3}.get(o[0],4),-o[2]));open(sys.argv[3],"w",encoding="utf8").write("group\tmac\tlines nowhere\tset aside\tsum\ttext\tset aside by an event of\tits text\tpath\tfirst lines\n"+"".join("\t".join(map(str,o))+"\n" for o in out))
for k,v in sorted(C.items()):print(v,*k)
