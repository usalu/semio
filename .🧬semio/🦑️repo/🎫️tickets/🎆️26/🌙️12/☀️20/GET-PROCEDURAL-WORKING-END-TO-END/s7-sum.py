"""🧾️ One line per slider run and the counts per case set: `s7-sum.py <jsonl>...`."""
import json, re, sys

for path in sys.argv[1:]:
    rows = [json.loads(line) for line in open(path)]
    ok = sum(bool(r.get("after", {}).get("ok")) for r in rows)
    drawn = sum(bool(r.get("after", {}).get("drawn")) for r in rows)
    print(path.rsplit("/", 1)[-1], f"ok {ok}/{len(rows)} drawn {drawn}/{len(rows)}")
    for r in rows:
        a = r.get("after", {})
        faults = sorted({re.sub(r"^[0-9.]+ ", "", f)[:110] for f in r.get("faults", [])})
        print(f"  {r['run']}: ok={a.get('ok')} drawn={a.get('drawn')} value={r.get('last')} changed={r.get('changed')} shape={a.get('shape') and (a['shape']['width'], a['shape']['height'])} vector={a.get('vector')} computing={a.get('computing')} settled={round(r.get('settled', 0))} busy={r.get('busy')} faults={len(r.get('faults', []))} {a.get('notices') or ''} {r.get('error', '')[:120]}")
        for f in faults[:2]:
            print("      ", f)
