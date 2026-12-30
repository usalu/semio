"""⚖️ Says where two collection plans differ."""
import json, sys

left, right = (json.load(open(path, encoding="utf8")) for path in sys.argv[1:3])
rows = lambda data: {plan["id"]: plan for plan in data["plans"]}
a, b = rows(left), rows(right)
print(f"TypeScript {left['seconds']:.1f} s, {len(a)} targets; Rust {right['seconds']:.1f} s, {len(b)} targets")
for name, plan in (("TypeScript", a), ("Rust", b)):
    gone = [row for target in plan.values() for row in target["removals"]]
    print(f"{name}: {len(gone)} removals, {sum(row[1] for row in gone)} bytes, {sum(len(target['kept']) for target in plan.values())} kept")
for target in sorted(set(a) | set(b)):
    if target not in a or target not in b:
        print(f"only in {'TypeScript' if target in a else 'Rust'}: {target}")
        continue
    x, y = a[target], b[target]
    for part in ("removals", "kept"):
        u, v = ({row[0]: row for row in data[part]} for data in (x, y))
        for name in sorted(set(u) | set(v)):
            if u.get(name) != v.get(name):
                print(f"{target} {part} {name}: TypeScript {u.get(name, [None])[1:]} Rust {v.get(name, [None])[1:]}")
    if x["total"] != y["total"]:
        print(f"{target} total: TypeScript {x['total']} Rust {y['total']}")
