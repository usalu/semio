#!/usr/bin/env python3
"""🔀️ joined-lines.py <trial folder of open-reset-trial.py> <tsv> <texts>: for each file that is neither the own text nor gone: are all lines the author wrote (own minus base) and all lines of the fleet (head minus base) there, and is it the join git makes? Counts also what the Mac sent by itself."""
import csv,glob,json,os,hashlib,subprocess,sys,tempfile
S,TSV,X=sys.argv[1:4];rd=lambda p:open(p,"rb").read();h=lambda b:hashlib.sha256(b).hexdigest();blob=lambda s:S+f"/store/v1/blobs/{s[:2]}/{s}";ev={};sent=[]
for o in("scratch-a","scratch-b"):
    for g in sorted(glob.glob(S+f"/store/v1/origins/{o}/segments/*.jsonl")):
        for l in open(g,encoding="utf8"):
            x=json.loads(l)
            if o=="scratch-a":ev.setdefault(x["path"],[]).append((x["hlc"],x.get("sha256")))
            else:sent.append(x["path"])
n=bad=0;L=lambda b:b.decode("utf8","replace").splitlines()
for r in csv.DictReader(open(TSV,encoding="utf8"),delimiter="\t"):
    p=r["path"];f=S+"/b/"+p;o=X+"/"+r["sum"]
    if not os.path.isfile(o) or not os.path.isfile(f):continue
    own,now=rd(o),rd(f)
    if own==now or p not in ev:continue
    E=sorted(ev[p]);base,head=rd(blob(E[0][1])),rd(blob(E[-1][1]));B,N=set(L(base)),set(L(now));mine=[l for l in L(own) if l not in B];theirs=[l for l in L(head) if l not in B];d=tempfile.mkdtemp()
    for k,v in(("o",own),("b",base),("t",head)):open(d+"/"+k,"wb").write(v)
    m=subprocess.run(["git","merge-file","-p","o","b","t"],cwd=d,stdout=subprocess.PIPE).stdout;a,b=sum(l not in N for l in mine),sum(l not in N for l in theirs);n+=1;bad+=a>0 or b>0 or m!=now
    print(p[-64:],f"| own {len(mine)}, missing {a} | theirs {len(theirs)}, missing {b} | git's join: {m==now}")
print(f"joined {n}, not right {bad}; sent by this Mac itself {len(sent)}",sent[:3])
