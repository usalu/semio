import datetime,hashlib,json,re,sys
"""Independent recomputation of the compile health rules from the language-agnostic fixture: landings are parsed with regular expressions, the blame ranking is a plain sort over explicit keys (dependency distance, matched path segments, newest first), the plan slices each workspace in directory order, and the job owner is the machine with the highest sha256 weight."""
def utf16(text): return text.encode("utf-16-be")
def parse(markdown):
    rows=[]
    for block in re.split(r"\n## ",markdown)[1:]:
        head=re.match(r"(.*?): (.*)\n",block);files=re.search(r"Files \([^)]*\): (.*?)\. Gates:",block);point=re.search(r"Rollback point `([^`]+)`",block)
        if not head or not point: continue
        stamp=re.search(r"-(\d{8})T(\d{6})-[0-9a-f]{6}$",point.group(1))
        if not stamp: continue
        when=datetime.datetime.strptime(stamp.group(1)+stamp.group(2),"%Y%m%d%H%M%S").replace(tzinfo=datetime.timezone.utc)
        rows.append({"id":point.group(1),"lane":head.group(1).split()[-1],"title":head.group(2),"atMs":int(when.timestamp()*1000),"paths":[re.sub(r"^[+~-]","",p) for p in files.group(1).split(", ")] if files else [],"exact":False})
    return rows
def main():
    doc=json.load(open(sys.argv[1]));crates={c["name"]:c for c in doc["crates"]}
    def closure(name):
        dist={name:0};todo=[name]
        while todo:
            n=todo.pop(0)
            for m in crates[n]["needs"]:
                if m not in dist: dist[m]=dist[n]+1;todo.append(m)
        return dist
    def blame(case):
        dist=closure(case["crate"]);ranked=[]
        for l in doc["landings"]:
            if not (case["fromMs"]<l["atMs"]<=case["toMs"]): continue
            best=None
            for path in l["paths"]:
                if not re.search(r"(\.rs|Cargo\.toml|Cargo\.lock|build\.rs)$",path): continue
                if path.endswith("Cargo.lock"): cand=(50,0)
                else:
                    cand=None
                    for member,steps in dist.items():
                        d=crates[member]["dir"]
                        if l["exact"]: m=1000 if path.startswith(d+"/") else 0
                        else:
                            parts=[x for x in path.split("/")[:-1] if x];m=0
                            for n in range(len(parts),0,-1):
                                prefix="/".join(parts[:n])
                                if d==prefix or d.endswith("/"+prefix): m=n;break
                        if m>0 and (cand is None or (steps,-m)<(cand[0],-cand[1])): cand=(steps,m)
                if cand and (best is None or (cand[0],-cand[1])<(best[0],-best[1])): best=cand
            if best: ranked.append((best[0],-best[1],-l["atMs"],l["id"]))
        ranked.sort(key=lambda r:(r[0],r[1],r[2],utf16(r[3])))
        return [r[3] for r in ranked][:case["limit"]]
    def plan():
        jobs=[]
        for family in ("tests","wasm"):
            spaces={}
            for name in sorted(crates,key=lambda n:utf16(crates[n]["dir"])):
                c=crates[name];wasm="wasm32" in c["source"] or c["workspace"]!=doc["rootManifest"]
                if family=="wasm" and not wasm: continue
                spaces.setdefault(c["workspace"],[]).append(name)
            for space in sorted(spaces,key=utf16):
                rows=spaces[space]
                for at in range(0,len(rows),doc["groupCrates"]):
                    part=rows[at:at+doc["groupCrates"]]
                    jobs.append({"id":family+":"+space+":"+hashlib.sha256("\0".join(part).encode()).hexdigest()[:8],"family":family,"workspace":space,"crates":part})
        return jobs
    def owner(job_id,origins):
        best=None;top=""
        for o in origins:
            w=hashlib.sha256((job_id+"\0"+o).encode()).hexdigest()
            if w>top: best,top=o,w
        return best
    jobs=plan()
    print(json.dumps({"landings":parse(doc["markdown"]),"blame":{c["id"]:blame(c) for c in doc["blame"]},"plan":jobs,"owners":{j["id"]:owner(j["id"],doc["idle"]) for j in jobs}}))
main()
