#!/usr/bin/env python3
"""🧾️ landings-unasked.py <YYYY-MM-DD HH:MM of the first look for own texts> <out.md> <out.jsonl>: every landing that left a rollback folder, with the files it touched and whether own texts of other machines were asked for: `never` (landed before the look existed), `cut` (an answer over 2.5 MB, rows may have been missing until 1 January, 02:36), `asked` (small enough). Sizes are those of the stage's texts, else of the old ones; a file with neither counts as unknown and its landing as `cut`. Reads only the rollback and stage folders."""
import json,os,sys,time
S=os.path.expanduser("~/.local/share/semio/");first=time.mktime(time.strptime(sys.argv[1],"%Y-%m-%d %H:%M"));END=time.mktime((2027,1,1,2,36,0,0,0,-1))
def files(d):return {os.path.relpath(os.path.join(r,f),d) for r,_,g in os.walk(d) for f in g}-{"rollback.json"}
def judge(at,size,blind,first=first):return "never" if at<first else "cut" if at<END and (size>2_500_000 or blind) else "asked"
rows=[];bad=[]
for x in sorted(os.listdir(S)):
    if "-rollback-" not in x or not os.path.isdir(S+x):continue
    try:j=json.load(open(S+x+"/rollback.json",encoding="utf8"));at=time.mktime(time.strptime(j["at"],"%Y-%m-%d %H:%M:%S"))
    except (OSError,ValueError,KeyError,TypeError):bad.append(x);continue
    old=files(S+x);p=old|set(j.get("new") or [])|set(j.get("deleted") or []);n=j.get("stage") or x.rsplit("-rollback-",1)[0];size=blind=0
    for q in p:
        f=next((f for f in(S+n+"/tree/"+q,S+x+"/"+q) if os.path.isfile(f)),None);size+=os.path.getsize(f)*4//3 if f else 0;blind+=f is None
    rows.append({"at":j["at"],"stage":n,"rollback":x,"kind":judge(at,size,blind),"megabytes":round(size/1e6,1),"unknown":blind,"paths":sorted(p)})
rows.sort(key=lambda r:r["at"]);json_=open(sys.argv[3],"w",encoding="utf8");[json_.write(json.dumps(r,ensure_ascii=False)+"\n") for r in rows];json_.close()
by={k:[r for r in rows if r["kind"]==k] for k in("never","cut","asked")};t=f"# Landings and the look for own texts\n\n{len(rows)} landings left a readable rollback folder, {rows[0]['at']} to {rows[-1]['at']}; {len(bad)} folders are of another kind and NOT judged (named at the end). Paths: `{os.path.basename(sys.argv[3])}`.\n\n| kind | landings | different files |\n|---|---|---|\n"
for k,v in by.items():t+=f"| {k} | {len(v)} | {len({p for r in v for p in r['paths']})} |\n"
days={}
for r in rows:days.setdefault(r["at"][:10],{}).setdefault(r["kind"],[]).append(r)
t+="\n| day | never | cut | asked |\n|---|---|---|---|\n"+"".join(f"| {d} | {len(v.get('never',[]))} | {len(v.get('cut',[]))} | {len(v.get('asked',[]))} |\n" for d,v in sorted(days.items()))+"\n## cut\n\n"+"".join(f"- {r['at']} `{r['stage']}`, {len(r['paths'])} files, {r['megabytes']} MB"+(f", {r['unknown']} sizes unknown" if r["unknown"] else "")+"\n" for r in by["cut"])+"\n## not judged\n\n"+"".join(f"- `{x}`\n" for x in bad)
open(sys.argv[2],"w",encoding="utf8").write(t);print(t.split("\n## cut")[0]);print("cut",len(by["cut"]),"not judged",len(bad),bad[:4])
