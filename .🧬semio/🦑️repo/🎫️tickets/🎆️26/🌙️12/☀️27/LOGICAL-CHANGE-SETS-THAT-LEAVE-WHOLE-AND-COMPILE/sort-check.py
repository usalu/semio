"""🔎️ Second look at <m>-sorted.json: new files against once.py (deleted, renamed or known elsewhere), ignored.py and stages; clean joins by age, newer authors and lines taken from others. Usage: python3 -I sort-check.py <m22> [--list]"""
import collections,json,os,sys,time
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";rows=json.load(open(L+m+"-sorted.json"));print(m,dict(collections.Counter(r["state"] for r in rows)))
ns={};exec(open(L+"ignored.py").read(),ns);exec(open(L+"once.py").read(),ns);new=[r["path"] for r in rows if r["state"]=="new-file"];ig=ns["ignored"](new);on=ns["once_live"](new)
for r in rows:
    if r["state"]=="new-file":
        w="git ignores it" if r["path"] in ig else on.get(r["path"])
        if w:r["state"]="new-but-known";r["why"]=str(w)
json.dump(rows,open(L+m+"-sorted.json","w"),ensure_ascii=False,indent=0)
day=lambda r:time.strftime("%d",time.localtime(r["time"]/1000));print("new files by day",sorted(collections.Counter(day(r) for r in rows if r["state"]=="new-file").items()));print("known names",collections.Counter(r["why"][:45] for r in rows if r["state"]=="new-but-known").most_common(8))
J=[r for r in rows if r["state"]=="clean-join"];print("joins by day",sorted(collections.Counter(day(r) for r in J).items()),"newer edits by others",sum(bool(r["newer-by"]) for r in J),"take lines of others",sum(r["lines-of-others-gone"]>0 for r in J))
for st in("conflict","no-base"):print(st,"by day",sorted(collections.Counter(day(r) for r in rows if r["state"]==st).items()))
if "--list" in sys.argv:
    for r in rows:
        if r["state"] in("new-file","clean-join","conflict","no-base","removed-since"):print(r["state"],day(r),r.get("distance","-"),"/",r.get("size","-"),r.get("lines-of-others-gone",""),",".join(r.get("newer-by",[]))[:40],r["path"][-120:])
