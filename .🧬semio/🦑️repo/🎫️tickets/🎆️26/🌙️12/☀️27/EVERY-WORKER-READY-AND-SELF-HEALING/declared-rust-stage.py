"""Builds a stage of the fetched Rust files (`declared-rust-fetch.py`) that live still lacks, the newest version when several workers have one. Argument: stage name; refuses an existing one."""
import json,os,shutil,sys
S=os.path.expanduser("~/.local/share/semio/");D=S+"declared-rust-2026-12-27/";root="/Users/ueli/Documents/semio/";T=S+sys.argv[1]+"/"
if os.path.exists(T): raise SystemExit("the stage exists")
best={}
for l in open(D+"manifest.tsv",encoding="utf-8").read().split("\n")[1:]:
    if not l: continue
    o,p,k,s,st,m=l.split("\t")
    if st=="saved" and not os.path.exists(root+p) and (p not in best or best[p][1]<int(m)): best[p]=(o,int(m))
for p,(o,_) in best.items(): f=T+"tree/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);shutil.copyfile(D+o+"/"+p,f)
json.dump({"version":1,"id":sys.argv[1],"lane":"agent","title":"Rust files live declares but the workers that wrote them could not publish","bases":{p:None for p in best},"deletes":[]},open(T+"stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1);print("stage",len(best))
