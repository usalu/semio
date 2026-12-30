"""🧷️ The sendings auto-rival.py could not join: which lines of the replaced version are missing on live now, who wrote both, and what the journals say about their order. Reads only. Usage: python3 -I not-joined.py <log> [--lines]"""
import collections,difflib,glob,json,os,re,sys,time
R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/"
rows=[]
for line in open(sys.argv[1],encoding="utf8"):
    hit=re.match(r"(\S+) NOT JOINED (\S+) over (\S+) lost (\d+) (.*) ([0-9a-f]{10}) ([0-9a-f]{10}) \| (.*)",line)
    if hit:rows.append(hit.groups())
want={r[4] for r in rows};history=collections.defaultdict(list)
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)<time.time()-15*86400:continue
    o=f.split("/")[6]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        for tail in [t for t in want if p.endswith(t)]:
            e=json.loads(l);history[tail].append((e["hlc"],o,e["operation"],e.get("sha256")or"",e.get("base")or"",p))
def text(sha):
    try:return open(S+f"blobs/{sha[:2]}/{sha}",encoding="utf8").read()
    except(OSError,UnicodeDecodeError):return None
for at,sender,other,lost,tail,new,old,why in rows:
    h=sorted(history[tail])
    if not h:print("NO JOURNAL",tail[-90:]);continue
    path=h[-1][5];full=lambda s:next((r[3] for r in h if r[3].startswith(s)),"")
    a,b=text(full(old)),text(full(new));live=open(R+path,encoding="utf8").read() if os.path.isfile(R+path) else None
    if a is None or b is None or live is None:print("GONE",sender,path[-90:],a is None,b is None,live is None);continue
    c=lambda t:collections.Counter(x.strip() for x in t.split("\n") if x.strip())
    missing=c(a)-c(live);added=c(live)-c(a);puts=[(time.strftime("%d %H:%M:%S",time.localtime(int(r[0][:13])/1000)),r[1],r[3][:6],r[4][:6]) for r in h][-5:]
    ratio=difflib.SequenceMatcher(None,a.split("\n"),live.split("\n"),autojunk=False).ratio()
    print(f"## {at} {sender} over {other}; live lacks {sum(missing.values())}, has {sum(added.values())} more, alike {ratio:.2f} :: {path[-150:]}");print("   ",puts)
    if "--lines" in sys.argv:
        for l in list(missing)[:12]:print("    -",l[:170])
        for l in list(added)[:12]:print("    +",l[:170])
