"""🧾️ One row for each unsent text of a Mac whose content lies in the store without a journal entry, apart from the 32 norm files every Mac has: path, sum, file time, bytes, and how live stands to it: same, older (live's text was sent before this file time), newer, earlier text of live's history, or live has none. From the records and the journals on the hub; asks no Mac. With --all every unsent text, and a last column whether it lies in the store. Usage: stored-list.py <m21> <out.tsv> [--all]"""
import collections,glob,hashlib,importlib.util,json,os,sys,time
H=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("c",H+"/stored-not-entered.py");c=importlib.util.module_from_spec(s);s.loader.exec_module(c);L="/Users/ueli/Documents/semio/"
m,out=sys.argv[1:3];ALL="--all" in sys.argv;stored=lambda x:os.path.isfile(f"{c.BLOBS}{x[:2]}/{x}");every={os.path.basename(f)[3:6]:c.rows(os.path.basename(f)[3:6]) for f in glob.glob(c.RECORD+"g1-m??.tsv")};C=c.common(every,stored)
R=[l.rstrip("\n").split("\t") for l in open(c.RECORD+f"g1-{m}.tsv",encoding="utf8")];R=[r for r in R if r[4].startswith("secured") and r[1] not in C and (ALL or stored(r[1]))];want={r[0] for r in R};J=collections.defaultdict(list)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if os.path.basename(f).startswith("."):continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:d=json.loads(l)
        except ValueError:continue
        if d.get("path") in want:J[d["path"]].append((d["hlc"],d.get("sha256"),f.split("/")[-3]))
K=collections.Counter();lines=["path\tsum\tfile time\tbytes\tlive\tlive's sum\tlive's text sent\tby"+("\tstored" if ALL else "")]
for p,x,t,n,_ in sorted(R):
    f=L+p;now=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None;j=sorted(J[p]);e=next((y for y in reversed(j) if y[1]==now),None) if now else None
    at=int(e[0][:13])/1000 if e else None;mine=time.mktime(c.key(t));k="live has none" if now is None else "same" if now==x else "earlier text of live's history" if x in {y[1] for y in j} else "live's time not known" if at is None else "live is older" if at<mine else "live is newer"
    K[k]+=1;lines.append("\t".join([p,x,t,n,k,now or "",time.strftime("%d.%m.%Y %T",time.localtime(at)) if at else "",e[2] if e else ""]+(["yes" if stored(x) else "no"] if ALL else [])))
open(out,"w",encoding="utf8").write("\n".join(lines)+"\n");print(m,len(R),dict(K));A=collections.Counter("ticket "+r[0].split("/🎫️tickets/")[1].split("/")[3] if "/🎫️tickets/" in r[0] else "/".join(r[0].split("/")[:3]) for r in R);print(A.most_common(8))
