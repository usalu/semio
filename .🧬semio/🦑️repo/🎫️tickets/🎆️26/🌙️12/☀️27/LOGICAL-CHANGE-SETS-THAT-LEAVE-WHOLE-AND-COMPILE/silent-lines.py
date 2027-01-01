"""🤫️ What a Mac wrote down and told nobody: newer texts replaced by a sending on an old base (.cache/f/conflicts/events.jsonl, reason stale-base or dropped-lines) and sendings refused (.cache/f/held-stale.jsonl, reason stale-writer). One row a case, newest first, as TSV.
silent-lines.py [<.cache/f folder>] > silent-lines.tsv"""
import collections,json,os,sys,time
F=(sys.argv[1] if len(sys.argv)>1 else "/Users/ueli/Documents/semio/.cache/f").rstrip("/");R={};C=collections.Counter();V="/Users/Shared/semio-store/v1/blobs/";W="/Users/ueli/Documents/semio/"
def rows(f):
    try:
        for l in open(f,errors="replace"):
            try:yield json.loads(l)
            except ValueError:pass
    except OSError:pass
for r in rows(F+"/conflicts/events.jsonl"):
    if r.get("reason") in("stale-base","dropped-lines"):R[(r["hlc"],r["path"])]=("TAKEN",r["reason"],r["hlc"],r["path"],r.get("local"),r["sha256"],r.get("base"))
for r in rows(F+"/held-stale.jsonl"):
    C[str(r.get("reason"))[:30]]+=1
    if r.get("reason")=="stale-writer":R.setdefault((r["hlc"],r["path"]),("REFUSED","stale-writer",r["hlc"],r["path"],r.get("head"),r["sha256"],r.get("base")))
import hashlib
def live(p):
    try:return hashlib.sha256(open(W+p,"rb").read()).hexdigest()
    except OSError:return None
print("what\treason\ttime\tsent by\tfile\ttext that stood there\ttext sent\tits base\tlive is now\tboth texts in the store")
n=collections.Counter()
for k in sorted(R,reverse=True):
    w,why,h,p,stood,sent,base=R[k];x=live(p);now="gone" if x is None else "the sent one" if x==sent else "the one that stood" if stood and x==stood else "another";n[(w,now)]+=1;n[(w,time.strftime("%m-%d",time.localtime(int(h[:13])/1000)))]+=1
    print(w,why,time.strftime("%d.%m. %T",time.localtime(int(h[:13])/1000)),h[21:],p,stood,sent,base,now,all(s and os.path.exists(f"{V}{s[:2]}/{s}") for s in(stood,sent)),sep="\t")
print({" ".join(k):v for k,v in sorted(n.items())},"| all reasons in held-stale:",dict(C.most_common(8)),file=sys.stderr)
