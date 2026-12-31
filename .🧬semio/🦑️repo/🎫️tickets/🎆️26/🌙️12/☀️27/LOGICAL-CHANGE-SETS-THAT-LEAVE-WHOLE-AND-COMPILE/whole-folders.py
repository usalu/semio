"""🗂️ Whole folders of a machine that neither live nor any journal knows, highest folder first. Each is asked in git history (all refs, any commit, read-only): `never` was never published anywhere, `git` once was and went (its last deleting commit follows). Needs <m>-full.json (a listing that still runs will do) and last-events.sqlite (old-pieces-watch.py keeps it) and git-folders-ever.txt (git log --all --no-renames --diff-filter=AD --name-status --format='@%h %ct'). Writes <m>-whole-folders.tsv. Folders a listing rule hides cannot appear.
Usage: python3 -B -I whole-folders.py <m02>"""
import collections,json,os,sqlite3,sys,time
m=sys.argv[1];C=os.path.dirname(os.path.abspath(__file__))+"/";L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S=json.load(open(L+m+"-full.json"));F=S["files"]
kd=set()
def up(p):
    q=os.path.dirname(p)
    while q and q not in kd:kd.add(q);q=os.path.dirname(q)
for p, in sqlite3.connect("file:"+L+"last-events.sqlite?mode=ro",uri=True).execute("select path from last"):up(p)
T=collections.defaultdict(list);memo={}
def new(q):
    if q not in memo:memo[q]=q not in kd and not os.path.isdir(R+q)
    return memo[q]
for p in F:
    q=os.path.dirname(p)
    if not q or not new(q):continue
    while os.path.dirname(q) and new(os.path.dirname(q)):q=os.path.dirname(q)
    T[q].append(p)
G={};at=""
for l in open(L+"git-folders-ever.txt",encoding="utf8",errors="replace"):
    l=l.rstrip("\n")
    if l[:1]=="@":at=l[1:];continue
    q=os.path.dirname(l[2:])
    while q:
        if q in T and q not in G:G[q]=(at,l[:1])
        q=os.path.dirname(q)
rows=[]
for k,v in T.items():
    t=sorted(F[p][1] for p in v);g=G.get(k);rows.append(("git" if g else "never",len(v),sum(F[p][0] for p in v),time.strftime("%d %b %H:%M",time.localtime(t[0]/1000)),time.strftime("%d %b %H:%M",time.localtime(t[-1]/1000)),(time.strftime("%d %b %Y",time.localtime(int(g[0].split()[1])))+" "+g[0].split()[0]) if g else "",k))
rows.sort(key=lambda r:(r[0]!="never","🎫️tickets" in r[6],-r[1]))
with open(C+m+"-whole-folders.tsv","w",encoding="utf8") as h:print("history","files","bytes","first written","last written","last commit in git","folder",sep="\t",file=h);[print(*r,sep="\t",file=h) for r in rows]
print(m,"listing",("whole" if S["done"] else "still running"),len(F),"files")
for k in("never","git"):
    for t in(False,True):
        s=[r for r in rows if r[0]==k and("🎫️tickets" in r[6])==t];print(" ",k,"tickets" if t else "source",len(s),"folders",sum(r[1] for r in s),"files")
for r in rows[:30]:print("  ",r[0],r[1],r[3],"-",r[4],r[5],r[6][-115:])
