"""🔁️ Before anything is called "only on that machine": which of the files saved from a machine (<m>-unsent.sqlite) does the hub hold already, with the same bytes, in the store, or in any older copy below ~/.local/share/semio (folder `unpublished-edits-*`, stages, rescues, other machines' databases)? Compares checksums, not names; hashes only files of a size that occurs. Writes <m>-known-copies.tsv.
Usage: nice python3 -I known-copies.py <m02>"""
import collections,glob,hashlib,json,os,sqlite3,sys
m=sys.argv[1];C=os.path.dirname(os.path.abspath(__file__))+"/";L=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/blobs/";d=sqlite3.connect(f"file:{L}{m}-unsent.sqlite?mode=ro",uri=True);U=d.execute("select path,sha256 from files").fetchall();W={s for _,s in U};F=collections.defaultdict(set)
for s in W:
    if os.path.isfile(f"{B}{s[:2]}/{s}"):F[s].add("store")
for f in glob.glob(L+"*-unsent.sqlite")+glob.glob(L+"*-lost.sqlite"):
    if os.path.basename(f).startswith(m+"-unsent"):continue
    try:
        for s, in sqlite3.connect(f"file:{f}?mode=ro",uri=True).execute("select sha256 from texts"):
            if s in W:F[s].add(os.path.basename(f))
    except sqlite3.Error:pass
import zlib
Z={s:len(zlib.decompress(z)) for s,z in d.execute("select sha256,z from texts") if s in W};N=set(Z.values())
names={os.path.basename(p) for p,_ in U}
for top in sorted(os.listdir(L)):
    if not os.path.isdir(L+top) or top.startswith(("rce-logs","kept-")):continue
    for a,ds,fs in os.walk(L+top):
        ds[:]=[x for x in ds if x not in("node_modules","target",".git")]
        for f in fs:
            p=a+"/"+f
            if f not in names and len(f)!=64:continue
            try:
                if os.path.getsize(p) not in N:continue
                s=hashlib.sha256(open(p,"rb").read()).hexdigest()
            except OSError:continue
            if s in W:F[s].add(top)
with open(C+m+"-known-copies.tsv","w",encoding="utf8") as h:
    print("copies","where","path",sep="\t",file=h);[print(len(F[s]),"; ".join(sorted(F[s])[:6]),p,sep="\t",file=h) for p,s in sorted(U)]
print(m,"saved files",len(U),"| in the store",sum("store" in F[s] for _,s in U),"| in another copy only",sum(bool(F[s]) and "store" not in F[s] for _,s in U),"| nowhere else on the hub",sum(not F[s] for _,s in U))
