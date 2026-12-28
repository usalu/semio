"""Builds where-the-gigabytes-2026-12-28.md from the saved disk counts (mesh verb status) of six workers: the ten largest entries without counting one twice where the count allows it, whose they are, and the sum of what is ours and can be made again. Usage: where-the-gigabytes.py <folder with <machine>.json>."""
import json,os,sys,time
S=sys.argv[1]+"/";T=os.path.dirname(os.path.abspath(__file__));G=lambda b:b/1e9
ASK={"~/.rb","~/.g","~/t","~/.cache/semio-wfc"}
out=["# Where the gigabytes are: six workers, 28 December 2026","","From the count each machine makes of itself (mesh verb `status`, read 06:01 to 06:05). Nothing was walked by me, nothing changed. GB = 10^9 bytes, free space in GiB.","","**Whose:** (a) ours, can be made again · (b) ours, needed · (c) a person's or unknown.","","**Limits.** \"Last written\" is not in these counts, so it is missing. Copies that share their space (clones) are counted in full in every place, so sums can be too high. A count marked incomplete misses folders. That `~/.cache/semio` is mostly the content store is concluded from the hub, where other left-over work folders lie in it too; not looked into on the workers."]
tot=[]
for m in "g1-m01 g1-m02 g1-m03 g1-m07 g1-m18 g1-m20".split():
    o=open(S+m+".json",encoding="utf-8",errors="replace").read();j=json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]["result"];d=j["disk"];c=d["census"];K={x["name"]:G(x["bytes"]) for x in d["categories"]};R={x["path"].replace("/Users/ueli","~"):(G(x["bytes"]),x["state"]) for x in c["rows"]};I={x["path"].replace("/Users/ueli","~"):G(x["bytes"]) for x in c["images"]}
    E=[];a=[]
    comp=sum(v for p,v in I.items() if p.startswith("~/.l/") and "/p-16c1dec9/" in p);img={p:v for p,v in I.items() if p.startswith("~/Documents/semio/.cache/b/")}
    if comp: E.append((comp,"Rust compiler store `~/.l/3f08/x/p-16c1dec9`","b","needed, the give-back leaves it out"))
    for p,v in img.items():
        n=p.split("/")[-2];E.append((v,f"image `{n}` (`.cache/b/{n}`)","b" ,"mounted; may give back what is empty inside"))
    E.append((K.get("worktree-source",0),"the checkout itself, with `.git` and `node_modules`","b","needed"))
    u=K.get("user-cache",0)
    if u: E.append((u,"`~/.cache/semio`, mostly our content store (`cas`)","a","own class `content-store`, runs only when asked for"));a.append(("content store",u))
    w=K.get("worktree-cache",0)+K.get("run-logs",0)+K.get("build-outputs",0)
    if w: E.append((w,"small caches, logs and build outputs of the checkout","a","classes `worktree-cache`, `build-outputs`; only when asked for"));a.append(("small caches",w))
    if K.get("replica-state"): E.append((K["replica-state"],"state of the sync","b","needed"))
    l=R.get("~/.l",(0,""))[0]-comp
    if l>0.5: E.append((l,"rest of `~/.l`: views, snapshots, old folders","a?","class `overlays`; keeps what is protected or unsaved, takes little"));
    doc=R.get("~/Documents",(0,""))[0]-K.get("worktree-source",0)-sum(img.values())-w-K.get("replica-state",0)
    if doc>1: E.append((doc,"rest of `~/Documents`, not broken down","c","unknown"))
    uc=R.get("~/.cache",(0,""))[0]-u
    if uc>1: E.append((uc,"rest of `~/.cache`"+(" (with `semio-wfc`, a question to the user)" if m=="g1-m20" else ""),"c","unknown"))
    for p,(v,s) in R.items():
        if p in("~/Documents","~/.l","~/.cache"): continue
        why="mixed: programs, and our machine state (`semio/state`) lies in it too" if p=="~/Library/Caches" else "system or programs" if p.startswith(("/System","/Library","/Applications","/private/var/db")) else "a question to the user" if p in ASK else "their backup of 11 December, never delete" if "semio-g1-m02-setup" in p else "unknown to us"
        E.append((v,f"`{p[:70]}`","c",why))
    E.sort(reverse=True);n=lambda b:"incomplete, "+str(c["pending"])+" folders open" if b else "complete"
    out+=["",f"## {m}: {j['diskFreeBytes']/2**30:.1f} GiB free",f"Count of {time.strftime('%H:%M',time.localtime(c['updatedMs']/1000))}, {n(not c.get('complete') and c['pending'])}. Other volumes of the disk (system, swap and others) {G(c['volume']['siblingBytes']):.0f} GB, not reached {G(c['volume']['unwalkedBytes']):.0f} GB.","","| GB | What | Whose | Why it stays |","|---|---|---|---|"]+[f"| {v:.1f} | {p} | {k} | {y} |" for v,p,k,y in E[:10]]
    out+=["",f"**Ours and rebuildable: {sum(v for _,v in a):.1f} GB** ("+", ".join(f"{q} {v:.1f}" for q,v in a)+f")"+(f"; perhaps part of the {l:.1f} GB in the rest of `~/.l`" if l>0.5 else "")+"."];tot.append((m,j['diskFreeBytes']/2**30,sum(v for _,v in a),l,[f"{p} {v:.1f} GB" for v,p,k,y in E if k=="c" and "system" not in y][:3]))
out+=["","## Sum","","| Machine | Free GiB | (a) ours and by its role a cache, GB | Rest of `~/.l`, GB | For its person: largest of theirs or unknown |","|---|---|---|---|---|"]+[f"| {m} | {f:.1f} | {x:.1f} | {max(l,0):.1f} | {'; '.join(p)} |" for m,f,x,l,p in tot]
open(T+"/where-the-gigabytes-2026-12-28.md","w",encoding="utf-8").write("\n".join(out)+"\n");print("\n".join(out[9:]))
