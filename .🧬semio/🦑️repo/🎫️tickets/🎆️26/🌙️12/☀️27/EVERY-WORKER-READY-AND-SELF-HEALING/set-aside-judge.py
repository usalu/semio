"""⚖️ Judges each secured set-aside text: its own lines are those that no published version of the path has (journals with their store texts, and live); they are lost only when the file on that Mac today and every later set-aside text of it lack them too. `joined` keeps every own line today, `no own line` holds only published lines, `part missing` lacks some. Writes the table. Usage: set-aside-judge.py <judged.json> <out.tsv> [--all]"""
import collections,glob,hashlib,json,os,sys,time
R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/";os.chdir(R)
rows=[x for x in json.load(open(sys.argv[1])) if not x["journal"] and (x["landings"] or "--all" in sys.argv)];P={x["path"] for x in rows};V=collections.defaultdict(set)
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)];j=l.find('"sha256":"')
        if p in P and j>0:V[p].add(l[j+10:j+74])
ln=lambda b:{x.strip() for x in b.decode("utf8","replace").split("\n") if x.strip()};rd=lambda p:open(p,"rb").read() if os.path.exists(p) else None;pub={};gap=collections.Counter()
for p in P:
    s=ln(rd(p) or b"")
    for h in V[p]:
        b=rd(B+"blobs/"+h[:2]+"/"+h)
        if b is None:gap[p]+=1
        else:s|=ln(b)
    pub[p]=s
C=collections.Counter();out=[];part=[]
for x in sorted(rows,key=lambda x:(x["mac"],x["path"],x["writtenMs"])):
    m,p=x["mac"],x["path"];b=rd(L+"set-aside-secured/"+m+"/"+x["sha256"]);t=L+"set-aside-now/"+m+"/"+hashlib.sha256(p.encode()).hexdigest();now=rd(t);own=miss=None
    if b is None:v="not secured, above 1 MiB" if x["bytes"]>2**20 else "not secured"
    else:
        own=ln(b)-pub[p]
        if not own:v="no own line"
        elif now is None:v="own lines, file today "+((rd(t+".error") or b"unread").decode())
        else:miss=own-ln(now);v="joined, all own lines there today" if not miss else "part missing"
    kind="lock" if p.endswith("Cargo.lock") else "other";C[(m,kind,v)]+=1
    if v=="part missing":part.append((x,own,miss))
    out.append("\t".join(map(str,[m,time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(x["writtenMs"]/1000)),x["landings"][0][1] if x["landings"] else "-",x["sha256"],x["bytes"],"yes" if b is not None else "no",v,"" if own is None else len(own),"" if miss is None else len(miss),p])))
open(sys.argv[2],"w",encoding="utf8").write("mac\tset aside\tlanding\tsum\tbytes\tsecured\tjudgement\town lines\tmissing today\tpath\n"+"\n".join(out)+"\n")
for k,v in sorted(C.items()):print(v,*k,sep=" | ")
print("paths whose published versions are not all in the store",len(gap));print("part missing, not lock:");seen=set()
for x,o,mi in part:
    if x["path"].endswith("Cargo.lock"):continue
    print(x["mac"],time.strftime("%d. %T",time.localtime(x["writtenMs"]/1000)),x["sha256"][:10],"own",len(o),"missing",len(mi),x["path"][-60:],"|",sorted(mi)[0][:110])
