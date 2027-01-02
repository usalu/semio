"""🚚 Paths of a Mac that no journal names and live does not have, although their TEXT was sent once under another path: the second half of a move whose first half, the deletion, went out. `secure-unsent.py` counts them as sent, because it looks at texts. Works on the last whole list of the Mac on the hub and live's ignore rules; asks no Mac. Writes `<mac>-paths-never-sent.tsv` beside the records: path, bytes, time, and whether a secured copy of that path exists. Usage: paths-that-never-left.py <m01> …"""
import glob,gzip,os,subprocess,sys,time
H=os.path.expanduser("~/.local/share/semio/own-texts-record/");L="/Users/ueli/Documents/semio/";known=set()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');j=l.find('"',i+8)
        if i>0:known.add(l[i+8:j])
git=set(subprocess.run(["git","--no-optional-locks","-c","core.quotepath=off","-C",L,"ls-files","-z"],capture_output=True,text=True).stdout.split("\0"))
for m in sys.argv[1:]:
    F=sorted(glob.glob(H+f"g1-{m}.files-*.tsv.gz"))[-1];c=[l.rstrip("\n").split("\t") for l in gzip.open(F,"rt",encoding="utf8")];c=[x for x in c if x[0] not in known and x[0] not in git and not x[0].startswith((".git/",".cache/"))]
    ign=set(subprocess.run(["git","--no-optional-locks","-C",L,"check-ignore","--no-index","--stdin","-z"],input="\0".join(x[0] for x in c)+"\0",capture_output=True,text=True).stdout.split("\0")) if c else set()
    have={l.split("\t")[0] for l in open(H+f"g1-{m}.tsv",encoding="utf8") if "\tsecured" in l};c=[x for x in c if x[0] not in ign and not os.path.exists(L+x[0])];gap=[x for x in c if x[0] not in have]
    with open(H+f"g1-{m}-paths-never-sent.tsv","w",encoding="utf8") as h:
        for p,n,at in sorted(c):h.write(f"{p}\t{n}\t{time.strftime('%d.%m.%Y %T',time.localtime(int(at)/1000))}\t{'secured' if p in have else 'NO COPY UNDER THIS PATH'}\n")
    print(m,F[-25:-7],"paths never sent and not on live",len(c),"| without a secured copy",len(gap),"| of them framework or plugins",sum(x[0].startswith(("🧰️framework/","✏️s/")) for x in gap))
