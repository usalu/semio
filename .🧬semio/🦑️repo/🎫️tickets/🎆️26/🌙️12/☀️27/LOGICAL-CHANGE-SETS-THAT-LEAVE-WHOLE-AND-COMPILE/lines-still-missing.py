"""🔦️ Of the sendings built on an older text (built-on-older.py): which of the lines they took are missing on live today? Reads the texts in the store and the one file on live. lines-still-missing.py <list> [<part of a line, to show that case whole>]"""
import collections,os,re,sys
V="/Users/Shared/semio-store/v1/blobs/";W="/Users/ueli/Documents/semio/";C=collections.Counter
raw=lambda b:[l.strip() for l in b.decode("utf8","replace").split("\n")];key=lambda L:C(l for l in L if len(l)>3)
def blob(part):
    d=V+part[:2];n=next((x for x in os.listdir(d) if x.startswith(part)),None) if os.path.isdir(d) else None
    return raw(open(d+"/"+n,"rb").read()) if n else None
rows=[]
for l in open(sys.argv[1],encoding="utf8"):
    m=re.match(r"(\S+ \S+) (g1-\w+) took (\d+) of (\d+) lines that (g1-\w+) had added (\S+),.*base (\w+), built on (\w+), sent (\w+) \| (.*)",l)
    if not m or (len(sys.argv)>2 and sys.argv[2] not in l):continue
    at,by,_,_,of,when,b,o,s,p=m.groups();B,O,S=blob(b),blob(o),blob(s)
    if None in(B,O,S):rows.append((0,"text no longer in the store",at,by,of,when,p,[]));continue
    took=(key(B)-key(O))-key(S);f=W+p
    if not os.path.isfile(f):rows.append((sum(took.values()),"FILE NOT ON LIVE",at,by,of,when,p,[]));continue
    live=key(raw(open(f,"rb").read()));miss=took-live;order=[x for x in B if x in miss];rows.append((sum(miss.values()),f"of {sum(took.values())}",at,by,of,when,p,order,b))
rows.sort(key=lambda r:-r[0])
if len(sys.argv)>2:
    for r in rows:print(*r[:7],sep=" | ");[print("   -",x[:200]) for x in dict.fromkeys(r[7])]
else:
    print("missing on live | of the lines taken | time | sent by | lines of | had come | file");[print(*r[:7],sep=" | ") for r in rows if r[0]];print(len(rows),"cases,",sum(1 for r in rows if not r[0]),"with nothing missing today")
