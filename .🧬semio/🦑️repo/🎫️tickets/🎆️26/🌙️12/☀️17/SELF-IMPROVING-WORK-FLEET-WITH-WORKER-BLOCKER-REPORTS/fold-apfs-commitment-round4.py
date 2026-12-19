"""🧹️ Round 4 of folding fleet-readiness auto-reports: re-normalizes the stored summaries of the open APFS host commitment blockers with the current report policy (the inline JSON tail is replaced by its reason, sizes and ids stripped) and folds every open blocker of one reason into the earliest open blocker of that reason by duplicate triage. Dry run by default, `--apply` triages."""
import json,os,re,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
MODULE=ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report"
POLICY=json.load(open(MODULE/"🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
PREFIX="APFS host commitment would exceed free space above its reserve"
def summary(line):
    for rule in POLICY["summaryRules"]: line=re.sub(rule["pattern"],rule["replacement"],line)
    return line.strip()[:POLICY["maximumSummaryCharacters"]].strip()
def repo(*args):
    return subprocess.run(["repo","blocker",*args],cwd=ROOT,capture_output=True,text=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
rows=json.loads(repo("list","--json").stdout)
blockers=rows.get("blockers",rows) if isinstance(rows,dict) else rows
groups={}
for b in sorted(blockers,key=lambda b:(b["firstAt"],b["id"])):
    if b["status"]!="open" or not b["summary"].startswith(PREFIX): continue
    text=summary(b["summary"])
    if not text.startswith(PREFIX): continue
    groups.setdefault(text,[]).append(b)
dry="--apply" not in sys.argv
folded=0
for text,members in sorted(groups.items(),key=lambda item:-len(item[1])):
    target=members[0]
    others=members[1:]
    print(f"{len(others):4d} -> {target['id']} (open) :: {text}")
    for other in others:
        folded+=1
        if dry: continue
        done=repo("triage",other["id"],"--decision=duplicate",f"--duplicate-of={target['id']}",f"--note=Same APFS host commitment fault as {target['id']} after report normalization (the inline JSON tail is folded to its reason, sizes ignored); filed before the reporter folded the JSON tail.")
        if done.returncode: print("  failed",other["id"],done.stderr.strip()[:200])
print(("would fold" if dry else "folded"),folded,"of",sum(len(m) for m in groups.values()),"open APFS commitment blockers in",len(groups),"groups")
