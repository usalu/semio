"""🕰️ XLSX as it stood on live at a minute, rebuilt from the commit 50d29c53c11 (27 December 2026, 04:35) and the journals after it, against live now: files that came since, went, or changed, by who sent them last, and every text whether it is at hand. Writes 🗑️generated/xlsx-state.json {path: [then, now, last sender since, minutes]}. Reads only; uses no text that was never sent. Usage, from the checkout root: python3 -I xlsx-state-at.py [<YYYY-mm-dd HH:MM>, 2026-12-27 16:00]"""
import collections,glob,hashlib,json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";X="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/";C="50d29c53c11";T0=time.mktime(time.strptime("2026-12-27 04:35:37","%Y-%m-%d %H:%M:%S"));AT=time.mktime(time.strptime(" ".join(sys.argv[1:3]) or "2026-12-27 16:00","%Y-%m-%d %H:%M"));B="/Users/Shared/semio-store/v1/blobs/"
git=lambda *a,**k:subprocess.run(["git","-c","core.quotepath=off",*a],capture_output=True,**k).stdout
then={}
for l in git("ls-tree","-r","-z",C,"--",X).decode().split("\0"):
    if l:m,p=l.split("\t",1);then[p]="git "+m.split()[2]
E=[]
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        if "xlsx" not in l:continue
        try:r=json.loads(l)
        except ValueError:continue
        t=int(r["hlc"].split("-")[0])/1000
        if t>T0 and r.get("path","").startswith(X):E.append((t,f.split("/")[-3],r["path"],r.get("sha256") if r.get("operation")=="put" else None))
last={}
for t,o,p,s in sorted(E,key=lambda e:e[0]):
    if t<AT:
        if s:then[p]=s
        else:then.pop(p,None)
    else:last[p]=(o,t)
now={p:hashlib.sha256(open(p,"rb").read()).hexdigest() for p in git("ls-files","-z","--",X).decode().split("\0") if p and os.path.isfile(p)}
for p in last:
    if os.path.isfile(p):now.setdefault(p,hashlib.sha256(open(p,"rb").read()).hexdigest())
def same(a,p):
    if a is None or p not in now:return False
    return a==now[p] if not a.startswith("git ") else hashlib.sha256(git("cat-file","blob",a[4:])).hexdigest()==now[p]
R={p:[then.get(p),now.get(p),*(last.get(p) or ("",0))] for p in set(then)|set(now) if not (then.get(p) and same(then[p],p))};K=collections.Counter()
for p,(a,b,o,t) in R.items():K[("came" if not a else "went" if not b else "changed",o or "no journal entry since")]+=1
gone=[p for p,(a,*_) in R.items() if a and not a.startswith("git ") and not glob.glob(B+a[:2]+"/"+a+"*")]
json.dump(R,open(D+"xlsx-state.json","w",encoding="utf8"),ensure_ascii=False);print("then",len(then),"files, now",len(now),"| differ",len(R),"| earlier text no longer at hand:",len(gone));[print(f"{n:4} {k[0]:8} last by {k[1]}") for k,n in K.most_common()]
