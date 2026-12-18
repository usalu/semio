"""🧹️ Folds the fleet-readiness auto-reports filed before the cause-line fix: re-derives each blocker's summary from its detail with the readiness reporter's schema rules and triages every later blocker of the same summary as a duplicate of the earliest."""
import json,re,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
MODULE=ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report"
POLICY=json.load(open(MODULE/"🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
ENV={"SEMIO_LANGUAGE":"en"}
def cause(lines):
    rows=[row for row in reversed(lines) if row.strip()]
    match=lambda patterns,row:any(re.search(p,row) for p in patterns)
    return next((r for r in rows if match(POLICY["causePatterns"],r)),None) or next((r for r in rows if not match(POLICY["noisePatterns"],r)),None) or (rows[0] if rows else "")
def summary(line):
    for rule in POLICY["summaryRules"]: line=re.sub(rule["pattern"],rule["replacement"],line)
    return line.strip()[:POLICY["maximumSummaryCharacters"]].strip()
def repo(*args):
    return subprocess.run(["repo","blocker",*args],cwd=ROOT,capture_output=True,text=True,env={**__import__("os").environ,**ENV})
rows=json.loads(repo("list","--json").stdout)
blockers=rows.get("blockers",rows) if isinstance(rows,dict) else rows
groups={}
for b in sorted(blockers,key=lambda b:(b["firstAt"],b["id"])):
    if b["status"]!="open" or not b["area"].startswith(POLICY["areaPrefix"]+" "): continue
    groups.setdefault((b["area"],summary(cause((b.get("detail") or b["summary"]).split("\n")))),[]).append(b["id"])
dry="--apply" not in sys.argv
for (area,text),ids in sorted(groups.items(),key=lambda item:-len(item[1])):
    print(f"{len(ids):4d}  {area} :: {text}  -> keep {ids[0]}")
    if dry: continue
    for other in ids[1:]:
        done=repo("triage",other,"--decision=duplicate",f"--duplicate-of={ids[0]}",f"--note=Same fault as {ids[0]} after cause-line normalization ({text}); filed before the readiness reporter picked the cause line.")
        if done.returncode: print("  failed",other,done.stderr.strip()[:200])
