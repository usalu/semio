"""🐍️ Independent oracle of the worktree cache sweep of the mesh collector: plays the language-agnostic fixture with the Python standard library only and prints one mismatch per line.
@see ../🧫️fixtures/🧹️worktree-cache.json
"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🧹️worktree-cache.json"),encoding="utf-8"))
bad=[]
kept_names=set(F["policy"]["protected"])|{n.split("/")[0] for n in F["ledger"]["ignored"]}
normal=max(F["ledger"]["unusedAgeMs"],F["ledger"]["quietMs"])
for case in F["cases"]:
    rows=[]
    for e in case["entries"]:
        if e["name"] in F["ledger"]["claimed"] or e["name"] in kept_names or e["name"].startswith("."): continue
        rows.append({"name":e["name"],"bytes":e["bytes"],"idle":e["idleMinutes"]*60000,"held":e.get("held",False),"mounted":e.get("mounted",False)})
    rows.sort(key=lambda r:(-r["bytes"],-r["idle"]) if case["emergency"] else (-r["idle"],-r["bytes"]))
    removed=[];kept={};total=0
    for r in rows:
        if case["targetBytes"] is not None and total>=case["targetBytes"]: break
        old=r["idle"]>=normal or (case["emergency"] and r["idle"]>=F["policy"]["emergencyAgeMs"] and r["bytes"]>=F["policy"]["emergencyMinimumBytes"])
        if not old: kept[r["name"]]="idle"
        elif r["mounted"]: kept[r["name"]]="mount"
        elif r["held"]: kept[r["name"]]="held"
        else: removed.append(r["name"]);total+=r["bytes"]
    if removed!=case["expect"]["removed"]: bad.append(f"{case['name']}: removed {removed} != {case['expect']['removed']}")
    if kept!=case["expect"]["kept"]: bad.append(f"{case['name']}: kept {kept} != {case['expect']['kept']}")
for row in F["oversize"]["rows"]:
    verdict="emptied" if row["apparentBytes"]>F["oversize"]["budgetBytes"] else "kept"
    if verdict!=row["expect"]: bad.append(f"oversize {row['name']}: {verdict} != {row['expect']}")
print("\n".join(bad),end="")
sys.exit(1 if bad else 0)
