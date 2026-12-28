"""Copies the content that a compared machine shares only as an unreferenced store blob (`known:store`, named by no journal) into `<destination>/tree-store-only`; existing copies are never replaced. Arguments: destination folders."""
import collections,glob,hashlib,json,os,shutil,sys
S="/Users/Shared/semio-store/v1/"
want={}
for d in sys.argv[1:]:
    want[d]=[l.split("\t") for l in open(d+"/manifest.tsv",encoding="utf-8",errors="replace").read().split("\n")[1:] if l]
    want[d]=[r for r in want[d] if len(r)>6 and r[6]=="known:store"]
shas={r[1] for rows in want.values() for r in rows};referenced=set()
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f: continue
    for l in open(f,encoding="utf-8",errors="replace"):
        i=l.find('"sha256":"')
        if i>=0 and l[i+10:i+74] in shas: referenced.add(l[i+10:i+74])
for d,rows in want.items():
    count=collections.Counter();size=0
    for r in rows:
        if r[1] in referenced: count["referenced"]+=1;continue
        target=os.path.join(d,"tree-store-only",r[0]);source=S+"blobs/"+r[1][:2]+"/"+r[1]
        if os.path.exists(target): count["there"]+=1;continue
        if not os.path.exists(source): count["blob gone "+r[5]]+=1;continue
        os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copyfile(source,target+".part")
        if hashlib.sha256(open(target+".part","rb").read()).hexdigest()!=r[1]: count["damaged"]+=1;os.remove(target+".part");continue
        os.rename(target+".part",target);count["saved "+r[5]]+=1;size+=int(r[2])
    print(os.path.basename(d),len(rows),dict(count),round(size/1e6,1),"MB")
