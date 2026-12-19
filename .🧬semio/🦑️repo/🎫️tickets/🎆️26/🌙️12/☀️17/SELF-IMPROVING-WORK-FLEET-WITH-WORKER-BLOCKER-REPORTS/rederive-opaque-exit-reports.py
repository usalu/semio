"""🔍️ Re-derives the cause of every open fleet-readiness blocker whose summary is only a run ending ("Run <id> ended with exit code N"): reads the cause line from the stored detail with the current report policy, groups by normalized cause, finds the existing blocker of that cause (or files one proper report, which dedupes by fingerprint) and triages the opaque reports as duplicates of it. Dry run by default, `--apply` reports and triages; the plan goes to `🗑️generated/opaque-exit-plan.json`.
@see ./opaque-exit-causes.md
"""
import json,os,re,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
MODULE=ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report"
POLICY=json.load(open(MODULE/"🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
STOP={"and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"}
OPAQUE=re.compile(r"^(?:Run|Lauf)\b.*\b(?:ended|endete)\b|failed with exit code \d+\s*$")
match=lambda patterns,row:any(re.search(pattern,row) for pattern in patterns)
def summary(line):
    for rule in POLICY["summaryRules"]: line=re.sub(rule["pattern"],rule["replacement"],line)
    return line.strip()[:POLICY["maximumSummaryCharacters"]].strip()
def cause(lines):
    rows=[row for row in reversed(lines) if row.strip()]
    return next((row for row in rows if match(POLICY["causePatterns"],row)),None) or next((row for row in rows if not match(POLICY["noisePatterns"],row)),None) or (rows[0] if rows else "")
def tokens(text):
    return " ".join(sorted({token for token in re.split(r"[\W_]+",text.lower()) if len(token)>=3 and token not in STOP},key=lambda token:token.encode("utf-8")))
def repo(*args):
    return subprocess.run(["repo","blocker",*args],cwd=ROOT,capture_output=True,text=True,env={**os.environ,"SEMIO_LANGUAGE":"en"})
blockers=json.loads(repo("list","--all","--json").stdout)["blockers"]
area=POLICY["area"]
opaque=[b for b in blockers if b["status"] in ("open","accepted","deferred") and (b.get("area") or "").startswith(area) and OPAQUE.search(summary(b["summary"]))]
families={}
for b in sorted(opaque,key=lambda b:(b["firstAt"],b["id"])):
    line=cause(b["detail"].split("\n"));text=summary(line)
    if OPAQUE.search(text) or not text: families.setdefault(("",""),[]).append(b);continue
    families.setdefault((b["category"],tokens(text)),[]).append(b)
known={}
for b in blockers:
    if b["status"] in ("open","accepted","deferred") and b not in opaque and (b.get("area") or "").startswith(area):
        known.setdefault((b["category"],tokens(summary(b["summary"]))),b)
dry="--apply" not in sys.argv
plan=[]
for key,members in sorted(families.items(),key=lambda item:-len(item[1])):
    first=members[0];text=summary(cause(first["detail"].split("\n")))
    target=known.get(key) if key[0] else None
    row={"summary":text,"count":len(members),"target":target["id"] if target else None,"members":[m["id"] for m in members]}
    if key==("",""):row["unresolved"]=True;plan.append(row);print(f"{len(members):4d} unresolved (no cause in detail): {row['members']}");continue
    if target is None and not dry:
        args=["report","--agent=fleet-readiness",f"--summary={text}","--severity=blocking","--category=tooling",f"--suggestion={first['suggestion']['summary']}","--suggestion-kind=fix","--scope=fleet",f"--area={area}",f"--detail={first['detail']}"]+[f"--evidence={e}" for e in first.get("evidence",[])]
        done=repo(*args,"--json")
        try:target=json.loads(done.stdout)["blocker"]
        except Exception:print("  report failed",done.stderr.strip()[:200],done.stdout[:200]);continue
        row["target"]=target["id"];row["filed"]=True
    plan.append(row)
    print(f"{len(members):4d} -> {row['target'] or '(new report)'} :: {text[:120]}")
    if dry or target is None:continue
    for member in members:
        if member["id"]==target["id"]:continue
        done=repo("triage",member["id"],"--agent=fleet-readiness","--decision=duplicate",f"--duplicate-of={target['id']}",f"--note=The run ending hid the cause; the log's own cause line is: {text[:140]}. Same cause as {target['id']}.")
        if done.returncode:print("  failed",member["id"],(done.stderr or done.stdout).strip()[:200])
out=Path(__file__).parent/"🗑️generated";out.mkdir(exist_ok=True)
json.dump(plan,open(out/"opaque-exit-plan.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(("planned" if dry else "applied"),sum(r["count"] for r in plan),"opaque reports in",len(plan),"families")
