"""📦️ Counts, from the records of `secure-unsent.py`, the unsent texts of each Mac whose content lies in the store although no journal names it, apart from the 32 old norm files every Mac has. With a moment, texts written before and since it are counted apart, because a new sync program does not send at its first start what lay unsent before. Asks no Mac: the figures are as old as the last look, which is printed. Usage: stored-not-entered.py [--since="dd.mm.yyyy HH:MM:SS"] [<m01> …] | test"""
import collections,glob,json,os,sys,time
RECORD=os.path.expanduser("~/.local/share/semio/own-texts-record/")
BLOBS="/Users/Shared/semio-store/v1/blobs/"
def key(t):
    """🗓️ Makes a "dd.mm.yyyy HH:MM:SS" comparable."""
    return time.strptime(t,"%d.%m.%Y %H:%M:%S")
def rows(m,record=RECORD):
    """📄️ The unsent rows of one Mac as (path, sum, time)."""
    with open(f"{record}g1-{m}.tsv",encoding="utf8") as h:R=[l.rstrip("\n").split("\t") for l in h]
    return [(r[0],r[1],r[2]) for r in R if r[4].startswith("secured")]
def count(R,stored,common,since=None):
    """🔢️ Counts unsent rows by stored or not, and by before or since the moment."""
    C=collections.Counter()
    for p,s,t in R:
        if s in common:continue
        C[("since " if since and key(t)>=key(since) else "before " if since else "")+("stored" if stored(s) else "not stored")]+=1
    return dict(sorted(C.items()))
def common(every,stored):
    """🧹️ The sums nearly every Mac holds and the store has: old files, no failed entry."""
    C=collections.Counter(s for R in every.values() for s in {r[1] for r in R});return {s for s,n in C.items() if n>=8 and stored(s)}
def test():
    """🧪️ Checks the split on made-up rows."""
    R=[("a","s1","01.01.2027 10:00:00"),("b","s2","02.01.2027 10:00:00"),("c","s3","02.01.2027 11:00:00"),("n","old","08.12.2026 10:00:00")];stored=lambda s:s!="s3"
    assert count(R,stored,{"old"})=={"stored":2,"not stored":1}
    assert count(R,stored,{"old"},"02.01.2027 10:00:00")=={"before stored":1,"since stored":1,"since not stored":1}
    assert common({str(i):R[3:] for i in range(8)},stored)=={"old"} and common({str(i):R[3:] for i in range(7)},stored)==set();print("all good")
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["test"]:test();sys.exit(0)
    since=next((x[8:] for x in a if x.startswith("--since=")),None);names=[x for x in a if not x.startswith("--")]
    stored=lambda s:os.path.isfile(f"{BLOBS}{s[:2]}/{s}");every={os.path.basename(f)[3:6]:rows(os.path.basename(f)[3:6]) for f in sorted(glob.glob(RECORD+"g1-m??.tsv"))};C=common(every,stored)
    L=json.load(open(RECORD+"last.json"))["macs"];print(time.strftime("%d.%m.%Y %T"),"left out as common",len(C))
    for m in names or every:print(m,"looked at",L["g1-"+m].get("wholeAt"),count(every[m],stored,C,since))
