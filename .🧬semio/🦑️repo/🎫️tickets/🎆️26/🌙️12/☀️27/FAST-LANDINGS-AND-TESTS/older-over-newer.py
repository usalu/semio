#!/usr/bin/env python3
"""⏪️ older-over-newer.py [<sender> | all] [<YYYY-MM-DD HH:MM since>] [--with-landings] [--with-passed-on] [--with-white-space]: every time a machine sent a text that SOMEBODY ELSE had sent earlier, after another machine had already sent a newer one for the same path: an old version going over an author's fresh one. Found by live-is-whole for the folder sync's manifest (31 December, 19:13:18 and 19:21:00, sent by the hub). A landing counts as long as the hub needs to send it out (two minutes and 0.4 s a file); texts brought by hand on record are named in BYHAND (live-is-whole, brought-by-hand-2026-12-31.md). Leaves out a text the same machine wrote first itself (going back is its author's right) and landings (rollback folders hold them). Says for each whether live still holds the older text today and whether the newer one is back. "Sent later" is not "newer" (live-is-whole, 1 January, 05:27: of 397 such files 376 differed in white space only, 20 more were old copies passed on): a later text counts only when its sender was the first ever to send it, and when more than white space differs. The switches bring the left out ones back. Reads the journals, the shared store, the landing records and live only."""
import bisect,collections,glob,hashlib,json,os,sys,time
STORE="/Users/Shared/semio-store/v1/origins/";S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
A=[a for a in sys.argv[1:] if not a.startswith("--")];with_=lambda s:"--with-"+s in sys.argv;BL="/Users/Shared/semio-store/v1/blobs/"
who=A[0] if A else "g1-server";since=time.mktime(time.strptime(A[1] if len(A)>1 else "2026-12-27 00:00","%Y-%m-%d %H:%M"))*1000
BYHAND={("🌎️hub/Cargo.toml","f2855a86")}
H=collections.defaultdict(list)
for f in glob.glob(STORE+"*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8"):
        try:e=json.loads(l)
        except ValueError:continue
        if e.get("operation")=="put" and e.get("sha256"):t,n,o=e["hlc"].split("-",2);H[e["path"]].append((int(t),int(n),o,e["sha256"],e.get("base")))
landed=collections.defaultdict(list)
for x in os.listdir(S):
    f=S+x+"/rollback.json"
    if "-rollback-" in x and os.path.isfile(f):
        try:j=json.load(open(f));t=time.mktime(time.strptime(j["at"],"%Y-%m-%d %H:%M:%S"))*1000;b=json.load(open(S+j["stage"]+"/stage.json"))["bases"]
        except (OSError,ValueError,KeyError):continue
        for p in b:landed[p].append((t,120000+len(b)*400))
def words(x,keep={}):
    """🔤️ The text of a sum without white space, None when the store does not hold it."""
    if x not in keep:
        keep[x]=next((b"".join(open(f,"rb").read().split()) for f in(BL+x[:2]+"/"+x,BL+x) if os.path.isfile(f)),None)
    return keep[x]
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;found=[]
for p,v in H.items():
    v.sort()
    for i,(t,_,o,x,base) in enumerate(v):
        if t<since or who!="all" and o!=who:continue
        before=v[:i];first=next((k for k,r in enumerate(before) if r[3]==x),None)
        if first is None or before[first][2]==o:continue
        newer=[r for r in before[max(k for k,r in enumerate(before) if r[3]==x)+1:] if r[2]!=o and r[3]!=x]
        if not with_("passed-on"):newer=[r for r in newer if next(q[2] for q in v if q[3]==r[3])==r[2]]
        if not newer or not with_("landings") and any(w-120000<t<w+spread for w,spread in landed.get(p,())) or (p,x[:8]) in BYHAND:continue
        n=newer[-1];a,b=words(x),words(n[3])
        if not with_("white-space") and a is not None and a==b:continue
        found.append((t,o,p,x,n,sha(L+p)))
now=[r for r in found if r[5]==r[3]]
print(f"{len(found)} times an older text went over a newer one (sender: {who}), {len({r[2] for r in found})} files; STILL THE OLDER TEXT ON LIVE: {len({r[2] for r in now})} files")
for t,o,p,x,n,l in sorted(found):
    print(time.strftime("%d %b %H:%M:%S",time.localtime(t/1000)),o,"sent",x[:8],"over",n[3][:8],"of",n[2],f"{(t-n[0])/1000:.1f} s later |","LIVE HOLDS THE OLDER" if l==x else "live holds the newer" if l==n[3] else "live holds another","|",p[-100:])
