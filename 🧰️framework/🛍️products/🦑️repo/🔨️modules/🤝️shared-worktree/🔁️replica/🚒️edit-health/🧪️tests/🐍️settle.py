"""🐍️ Independent oracle of the settle rule of the edit health wait: for every case it prints the milliseconds until the failing files of all live broken lanes have been quiet for the settle window, derived with plain Python from the policy numbers (no shared code)."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🔣️settle.json"),encoding="utf8"))
pol=json.load(open(os.path.join(here,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
out=[]
for case in fx["cases"]:
    now=case["nowMs"];worst=0
    for record in case["records"]:
        for lane in record["lanes"]:
            if lane["status"]!="broken" or now-lane["atMs"]>pol["staleMilliseconds"]:continue
            stamps=[case["written"].get(f,lane["sinceMs"]) for f in lane["files"]]+[lane["sinceMs"]]
            if len(lane["files"])>=pol["maximumFiles"]:stamps.append(lane["atMs"])
            last=min(now,max(stamps))
            worst=max(worst,last+pol["settleMilliseconds"]-now)
    out.append([case["id"],worst])
json.dump(out,sys.stdout,ensure_ascii=False)
