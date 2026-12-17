"""🧭 Check a proposed cut-bound browser evidence bundle without launching a service."""
from pathlib import Path
import hashlib
import json
import re
import sys
import tempfile

PHASES = ("cut", "components", "activation", "ready", "browser-en", "browser-de")

def check(bundle):
    if not isinstance(bundle, dict):
        return ["invalid bundle"]
    errors = []
    cut = bundle.get("cut")
    if not isinstance(cut, str) or re.fullmatch(r"[0-9a-f]{64}", cut) is None:
        errors.append("invalid cut")
    if bundle.get("platform") not in ("macos", "linux", "windows") or bundle.get("renderer") != "react":
        errors.append("invalid lane")
    events = bundle.get("events", [])
    if not isinstance(events, list):
        return ["invalid events"]
    phases = {}
    for event in events:
        if not isinstance(event, dict) or event.get("phase") not in PHASES or event.get("phase") in phases:
            errors.append("unknown or duplicate phase")
            continue
        phase = event["phase"]
        phases[phase] = event
        if event.get("cut") != cut or type(event.get("exit")) is not int or event["exit"] != 0:
            errors.append(phase + ": cut or result")
        start, end = event.get("start_ms"), event.get("end_ms")
        if type(start) is not int or type(end) is not int or start < 0 or end < start:
            errors.append(phase + ": time")
        evidence = event.get("evidence")
        if not isinstance(evidence, list) or not evidence:
            errors.append(phase + ": missing evidence")
            continue
        for item in evidence:
            try:
                path = Path(item["path"])
                expected = item["sha256"]
                if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != expected:
                    errors.append(phase + ": evidence mismatch")
            except (OSError, KeyError, TypeError, ValueError):
                errors.append(phase + ": invalid evidence")
    for phase in PHASES:
        if phase not in phases:
            errors.append(phase + ": missing")
    for before, after in (("cut", "components"), ("components", "activation"), ("activation", "ready"), ("ready", "browser-en"), ("ready", "browser-de")):
        if before in phases and after in phases:
            end, start = phases[before].get("end_ms"), phases[after].get("start_ms")
            if type(end) is int and type(start) is int and start < end:
                errors.append(before + " -> " + after + ": premature")
    return errors

def self_test():
    import copy
    import sqlite3
    root = Path(__file__).parent / "🗑️generated"
    root.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="gate-", dir=root) as work:
        path = Path(work) / "proof"; path.write_text("source-bound evidence")
        item = {"path":str(path),"sha256":hashlib.sha256(path.read_bytes()).hexdigest()}
        cut = "a" * 64
        bundle = {"cut":cut,"platform":"macos","renderer":"react","events":[{"phase":name,"cut":cut,"exit":0,"start_ms":i*10,"end_ms":i*10+5,"evidence":[item]} for i,name in enumerate(PHASES)]}
        assert check(bundle) == []
        with sqlite3.connect(":memory:") as database:
            database.execute("create table event (phase text, start integer, finish integer)")
            database.executemany("insert into event values (?,?,?)", [(event["phase"],event["start_ms"],event["end_ms"]) for event in bundle["events"]])
            assert database.execute("select count(*) from event a join event b on (a.phase,b.phase) in ((?,?),(?,?),(?,?),(?,?),(?,?)) where b.start<a.finish",("cut","components","components","activation","activation","ready","ready","browser-en","ready","browser-de")).fetchone()[0] == 0
        stale = copy.deepcopy(bundle); stale["events"][2]["cut"] = "b"*64; assert check(stale)
        premature = copy.deepcopy(bundle); premature["events"][4]["start_ms"] = 1; assert check(premature)
        missing = copy.deepcopy(bundle); missing["events"].pop(); assert check(missing)
        failed = copy.deepcopy(bundle); failed["events"][5]["exit"] = 1; assert check(failed)
        path.write_text("tampered"); assert check(bundle)
    print("phase gate validator: positive and five negative cases passed")

if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 2:
        bundle = json.loads(Path(sys.argv[1]).read_text())
        errors = check(bundle)
        print(json.dumps({"valid":not errors,"errors":errors}))
        raise SystemExit(bool(errors))
    else:
        raise SystemExit("usage: repo tools exec --light python3 -- browser-phase-gate-prototype.py <bundle.json>|--self-test")
