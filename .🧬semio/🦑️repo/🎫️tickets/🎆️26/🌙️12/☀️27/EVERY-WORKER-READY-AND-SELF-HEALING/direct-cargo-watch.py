"""Lists Cargo runs that were started directly and not through `repo cargo`, on every worker, from the guard's record in the store (`memory.json`: subjects of kind `cargo` whose command begins with `cargo`, without a `cargo` booking that began up to a minute before). Keeps per run machine, first and last sight, largest memory and command in `direct-cargo.json`; says each new one once. Reads the store only. Ends at `STOP-DIRECT-CARGO` in the generated folder."""
import json,os,re,time
T=os.path.dirname(os.path.abspath(__file__));O="/Users/Shared/semio-store/v1/origins/";F=T+"/direct-cargo.json";K=json.load(open(F,encoding="utf-8")) if os.path.exists(F) else {};last={}
while not os.path.exists(T+"/🗑️generated/STOP-DIRECT-CARGO"):
    new=False
    for o in sorted(os.listdir(O)):
        if not o.startswith("g1-"): continue
        try: j=json.load(open(O+o+"/memory.json"))
        except Exception: continue
        if last.get(o)==j["atMs"] or time.time()*1000-j["atMs"]>600000: continue
        last[o]=j["atMs"]
        for t in (j.get("subjects") or {}).get("top") or []:
            c=t.get("owner") or ""
            if t.get("kind")!="cargo" or not re.match(r"(\S*/)?cargo(\.exe)? (?!metadata|fetch|update|generate-lockfile)",c): continue
            try: G=json.load(open(O+o+"/grants.json"))
            except Exception: G={"top":[],"atMs":0}
            born=j["atMs"]-1000*t["elapsedSeconds"]
            if any(g["operation"]=="cargo" and -15000<born-(G["atMs"]-1000*g["ageSeconds"])<60000 for g in G["top"]): continue
            k=f"{o} {t['pid']}";r=K.setdefault(k,{"machine":o,"mode":j["mode"],"firstMs":j["atMs"]-1000*t["elapsedSeconds"],"megabytes":0,"command":c});new=True
            if r["megabytes"]==0: print(time.strftime("%T"),"DIRECT CARGO",o,j["mode"],t["megabytes"],"MB",c[:200].encode("utf-8","replace").decode(),flush=True)
            r["megabytes"]=max(r["megabytes"],t["megabytes"]);r["lastMs"]=j["atMs"]
    if new:
        with open(F+".new","w",encoding="utf-8") as f: json.dump(K,f,indent=1)
        os.replace(F+".new",F)
    time.sleep(4)
