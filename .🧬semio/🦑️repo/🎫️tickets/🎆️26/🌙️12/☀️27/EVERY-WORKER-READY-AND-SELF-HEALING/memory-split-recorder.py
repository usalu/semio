"""Keeps the memory split of the guard (`memory.json` of every worker in the store: subjects by kind, largest ones, tree) whenever our processes on a worker pass 8 GB, one JSON line per new record, in `memory-splits.jsonl`; says once per ten minutes and machine when they pass 12 GB. Reads the store only. Ends at `STOP-MEMORY-SPLIT` in the generated folder."""
import json,os,time
T=os.path.dirname(os.path.abspath(__file__));O="/Users/Shared/semio-store/v1/origins/";last={};said={}
while not os.path.exists(T+"/🗑️generated/STOP-MEMORY-SPLIT"):
    for o in os.listdir(O):
        if not o.startswith("g1-m"): continue
        try: j=json.load(open(O+o+"/memory.json"))
        except Exception: continue
        if j["atMs"]==last.get(o) or time.time()*1000-j["atMs"]>600000: continue
        last[o]=j["atMs"];s=j.get("subjects") or {};mb=s.get("megabytes") or 0
        if mb>8000 or o=="g1-m06" and mb>4000:
            with open(T+"/memory-splits.jsonl","a",encoding="utf-8") as f: f.write(json.dumps({"origin":o,"atMs":j["atMs"],"mode":j["mode"],"level":j["level"],"available":j["host"]["availableMegabytes"],"swap":j["host"]["swapUsedMegabytes"],"subjects":s,"tree":j.get("tree"),"others":j.get("others"),"grants":j.get("grants")})+"\n")
            if mb>12000 and time.time()-said.get(o,0)>600: said[o]=time.time();print(time.strftime("%T"),"SPLIT",o,mb,"MB",json.dumps(s.get("byKind"))[:400],flush=True)
    time.sleep(3)
