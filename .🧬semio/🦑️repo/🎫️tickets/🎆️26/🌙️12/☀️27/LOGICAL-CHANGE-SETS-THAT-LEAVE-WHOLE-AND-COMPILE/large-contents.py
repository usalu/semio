"""🐘️ Finds contents above 1 MiB in the store that no journal knows (a machine uploads its unsent files again in every publish pass, so an unsent large file usually lies there) and matches them by exact size with a machine's listing. Writes large-contents.tsv: size, first stored, last touched, checksum, candidates. Three readers, reads only.
Usage: nice python3 -u -I large-contents.py <m03> [days since first stored=12]"""
import collections,concurrent.futures as c,glob,json,os,sys,time
C=os.path.dirname(os.path.abspath(__file__))+"/";m=sys.argv[1];since=time.time()-86400*float(sys.argv[2] if len(sys.argv)>2 else 12);B="/Users/Shared/semio-store/v1/blobs/";T=time.time();big=[]
def one(d):
    o=[]
    for e in os.scandir(B+d):
        if e.name.startswith("._"):continue
        try:s=e.stat(follow_symlinks=False)
        except OSError:continue
        if s.st_size>1<<20 and s.st_birthtime>since:o.append((s.st_size,s.st_birthtime,s.st_mtime,e.name))
    return o
D=sorted(x for x in os.listdir(B) if len(x)==2)
with c.ThreadPoolExecutor(3) as p:
    for i,o in enumerate(p.map(one,D),1):
        big+=o
        if i%32==0:print(time.strftime("%T"),i,"of",len(D),"folders,",len(big),"large",flush=True)
names={x[3] for x in big};known=set()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        j=l.find('"sha256":"');s=l[j+10:j+74]
        if j>=0 and s in names:known.add(s)
size=collections.defaultdict(list)
for q,v in json.load(open(os.path.expanduser(f"~/.local/share/semio/{m}-full.json")))["files"].items():
    if v[0]>1<<20:size[v[0]].append(q)
with open(C+"large-contents.tsv","w",encoding="utf8") as h:
    for z,b,t,n in sorted(big,reverse=True):
        if n not in known:h.write("\t".join((str(z),time.strftime("%d %H:%M",time.localtime(b)),time.strftime("%d %H:%M",time.localtime(t)),n," | ".join(size.get(z,[]))))+"\n")
u=[x for x in big if x[3] not in known];hot=[x for x in u if time.time()-x[2]<1800];print(len(big),"large contents,",len(u),"in no journal,",sum(x[0] in size for x in u),"with the exact size of a file of",m,"|",len(hot),"touched in 30 min,",sum(x[0] for x in hot)>>20,"MiB |",round(time.time()-T),"s")
