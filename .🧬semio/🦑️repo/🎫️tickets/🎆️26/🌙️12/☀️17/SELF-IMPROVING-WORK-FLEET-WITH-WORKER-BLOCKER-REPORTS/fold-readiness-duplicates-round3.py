"""🧹️ Round 3 of folding fleet-readiness auto-reports: re-normalizes every open readiness blocker's stored summary with the current report policy (paths, digests, sizes and ids stripped) and folds every open blocker of the same normalized cause (never an uninformative run ending), whatever its stage, into one target by duplicate triage. Dry run by default, `--apply` triages."""
import json,os,re,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
MODULE=ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report"
POLICY=json.load(open(MODULE/"🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
STOP={"and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"}
def summary(line):
    for rule in POLICY["summaryRules"]: line=re.sub(rule["pattern"],rule["replacement"],line)
    return line.strip()[:POLICY["maximumSummaryCharacters"]].strip()
UNINFORMATIVE=re.compile(r"^(?:Run|Lauf)\b.*\b(?:ended|endete)\b|failed with exit code \d+\s*$")
def tokens(text):
    return " ".join(sorted({t for t in re.split(r"[\W_]+",text.lower()) if len(t)>=3 and t not in STOP},key=lambda t:t.encode("utf-8")))
def repo(*args):
    return subprocess.run(["repo","blocker",*args],cwd=ROOT,capture_output=True,text=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
rows=json.loads(repo("list","--json").stdout)
blockers=rows.get("blockers",rows) if isinstance(rows,dict) else rows
area=POLICY.get("area",POLICY.get("areaPrefix"))
groups={}
for b in sorted(blockers,key=lambda b:(b["firstAt"],b["id"])):
    if b["status"] not in ("open","accepted","deferred") or not (b.get("area") or "").startswith(area): continue
    text=summary(b["summary"])
    if UNINFORMATIVE.search(text): continue
    groups.setdefault((b["category"],tokens(text)),[]).append(b)
dry="--apply" not in sys.argv
folded=0
for (category,key),members in sorted(groups.items(),key=lambda item:-len(item[1])):
    target=next((m for m in members if m["status"]!="open"),members[0])
    others=[m for m in members if m["status"]=="open" and m["id"]!=target["id"]]
    if not others: continue
    print(f"{len(others):4d} -> {target['id']} ({target['status']}) :: {summary(target['summary'])[:110]}")
    for other in others:
        folded+=1
        if dry: continue
        done=repo("triage",other["id"],"--decision=duplicate",f"--duplicate-of={target['id']}",f"--note=Same cause as {target['id']} after report normalization (stage, log path and sizes ignored); filed before the readiness reporter dropped the stage from the fingerprint.")
        if done.returncode: print("  failed",other["id"],done.stderr.strip()[:200])
print(("would fold" if dry else "folded"),folded,"of",len(blockers),"listed blockers")
