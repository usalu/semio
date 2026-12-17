#!/usr/bin/env python3
"""🐍️ Independent oracle of the attach laws of `../🟨️.mjs`: it reads only the declared policy of `../🧬️schema/🔣️.json` and the cases of `🔣️.json` and prints the typed code of each run result and the outcome of each scripted attach sequence. Python 3.9 compatible."""
import json,os,sys,re,tempfile,pathlib,stat
HERE=os.path.dirname(os.path.abspath(__file__))
policy=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
cases=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
def code(ran):
    if ran.get("timedOut"): return "attach-timeout"
    if any(text in ran.get("message","") for text in policy["busyTexts"]): return "attach-busy"
    return "attach-refused"
def run(case):
    attached=False;failed=None;retries=0;forced=[];sleeps=[];attempt=0
    for step in case["script"]:
        if step.get("ok") or step.get("mountsAfter"): attached=True;break
        c=code(step)
        if c not in policy["retryableCodes"] or attempt+1>=policy["maximumAttempts"]: failed=c;break
        forced+=[row["device"] for row in case["stale"] if row["pid"] in case["dead"]]
        retries+=1;sleeps.append(policy["backoffMilliseconds"][min(attempt,len(policy["backoffMilliseconds"])-1)]);attempt+=1
    return {"attached":attached,"failed":failed,"retries":retries,"forced":forced,"sleeps":sleeps}
def quarantine(case):
    mode=case["mode"]
    with tempfile.TemporaryDirectory() as directory:
        root=pathlib.Path(directory);events=root/".fseventsd";events.mkdir();(events/"no_log").touch();marker=root/".metadata_never_index";marker.touch()
        if mode=="unknown": (root/"data").write_text("keep")
        if mode=="extra-event": (events/"other").write_text("keep")
        if mode=="nonempty-marker": marker.write_text("keep")
        if mode=="symlink-marker": marker.unlink();marker.symlink_to(events/"no_log")
        def empty_file(path):
            facts=path.lstat();return stat.S_ISREG(facts.st_mode) and facts.st_nlink==1 and facts.st_size==0
        clean=sorted(p.name for p in root.iterdir())==[".fseventsd",".metadata_never_index"] and sorted(p.name for p in events.iterdir())==["no_log"] and empty_file(marker) and empty_file(events/"no_log")
        return clean and mode not in {"attached","foreign","wrong-mount","unknown-inventory","unknown-mount"}
print(json.dumps({"codes":[code(row["ran"]) for row in cases["codes"]],"runs":[run(row) for row in cases["runs"]],"quarantine":[quarantine(row) for row in cases["quarantine"]],"ownership":[any(" on "+row["mount"]+" (" in line and bool(re.search(r"[(,]\s*noowners\s*[,)]",line)) for line in row["table"].splitlines()) for row in cases["ownership"]]}))
