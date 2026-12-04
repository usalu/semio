import argparse
import json
import hashlib
from pathlib import Path

def lines(path):
    try:
        text = path.read_text().splitlines()
    except FileNotFoundError:
        return []
    rows = []
    for line in text:
        try:
            value = json.loads(line)
            if isinstance(value, dict):
                rows.append(value)
        except json.JSONDecodeError:
            pass
    return rows

def correlate(previous, current, baseline, evictions, retention):
    pre = {(r["crate"], r["key"]): r["physical"] for r in baseline["observations"]}
    result = []
    for row in current:
        key = (row.get("crate"), row.get("key"))
        if row.get("kind") not in ("hit", "remote-hit", "miss") or pre.get(key) != "entry-absent":
            continue
        replay = [r for r in previous if (r.get("crate"), r.get("key")) == key and r.get("kind") == "broker-replay"]
        pairs = [(r, h) for r in replay for h in previous if h.get("kind") == "remote-hit" and h.get("pid") == r.get("pid") and h.get("crate") == key[0] and h.get("key") == key[1] and h.get("atMs", 0) <= r.get("atMs", 0)]
        if not pairs:
            continue
        r, h = max(pairs, key=lambda pair: pair[0]["atMs"])
        start, end = r["atMs"], baseline["atMs"]
        if start > end:
            continue
        between = lambda records, field: [e for e in records if start <= e.get(field, -1) <= end]
        capacity_events = between(evictions, "atMs")
        observed_variants = [
            {"atMs": event["atMs"], "pid": event.get("pid"), "role": event.get("role")}
            for event in capacity_events
            if event.get("reason") == "capacity" and isinstance(event.get("unitKeys"), list)
            and key[1] in event["unitKeys"]
        ]
        result.append({"crate": key[0], "key": key[1], "priorRemoteHitMs": h["atMs"], "priorReplayMs": start, "priorPid": r["pid"], "baselineMs": end, "current": row["kind"], "currentReason": row.get("reason"), "recordedCapacityVariantRemovals": observed_variants, "aggregateEvictions": capacity_events, "aggregateRetention": between(retention, "sweptAt"), "retirementCause": "unknown"})
    return result

def selftest():
    previous = [{"crate":"x","key":"k","kind":"remote-hit","pid":4,"atMs":10},{"crate":"x","key":"k","kind":"broker-replay","pid":4,"atMs":12}]
    current = [{"crate":"x","key":"k","kind":"miss","atMs":30}]
    baseline = {"atMs":20,"observations":[{"crate":"x","key":"k","physical":"entry-absent"}]}
    evictions = [{"atMs":11,"capacity":1},{"atMs":15,"capacity":2},{"atMs":21,"capacity":3}]
    result = correlate(previous,current,baseline,evictions,[])
    assert len(result)==1 and result[0]["aggregateEvictions"]==[evictions[1]] and result[0]["retirementCause"]=="unknown"
    event = {"atMs": 16, "pid": 8, "role": "guard", "reason": "capacity", "unitKeys": ["k"], "omittedUnitKeys": 3}
    with_evidence = correlate(previous,current,baseline,evictions+[event],[])[0]
    assert with_evidence["recordedCapacityVariantRemovals"] == [{"atMs": 16, "pid": 8, "role": "guard"}]
    assert with_evidence["retirementCause"] == "unknown"
    previous[1]["pid"]=5
    assert correlate(previous,current,baseline,evictions,[])==[]
    print("same-process replay, time bounds and unknown-cause checks passed")

if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--self-test",action="store_true")
    parser.add_argument("--store",type=Path)
    parser.add_argument("--baseline",type=Path)
    parser.add_argument("--previous")
    parser.add_argument("--current")
    args=parser.parse_args()
    if args.self_test:
        selftest()
    else:
        baseline=json.loads(args.baseline.read_text())
        assert baseline["lane"]==args.previous
        assert hashlib.sha256((args.store/"x"/(args.previous+".jsonl")).read_bytes()).hexdigest()==baseline["events"]
        result=correlate(lines(args.store/"x"/(args.previous+".jsonl")),lines(args.store/"x"/(args.current+".jsonl")),baseline,lines(args.store/"y/evictions.1.jsonl")+lines(args.store/"y/evictions.jsonl"),lines(args.store/"retention.jsonl"))
        print(json.dumps(result,indent=2))
