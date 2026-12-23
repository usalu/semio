"""Which units two passes have in common, from the unit graphs a component build keeps (`l/unit-graph-*.json`): a unit is its package, target, features, profile, platform and, recursively, its dependencies. First with the locked third-party versions, then with every version ignored (aligned locks)."""
import hashlib, json, re, sys
sys.setrecursionlimit(100000)
directory, passes = sys.argv[1], sys.argv[2:]
def load(name, aligned):
    units = json.load(open(f"{directory}/unit-graph-prototype-{name}-lean.json", encoding="utf8"))["units"]
    memo = {}
    def identity(index):
        if index in memo: return memo[index]
        unit = units[index]; package = unit["pkg_id"]; third = package.startswith("registry+")
        if third and aligned: package = re.sub(r"@[^@]*$", "", package)
        source = unit["target"]["src_path"] if not third else unit["target"]["name"]
        value = json.dumps([package, unit["target"]["name"], unit["target"]["kind"], source, sorted(unit["features"]), unit["profile"], unit["platform"], unit["mode"], sorted((row["extern_crate_name"], identity(row["index"])) for row in unit["dependencies"])], sort_keys=True)
        memo[index] = hashlib.sha256(value.encode()).hexdigest(); return memo[index]
    return {identity(index): units[index] for index in range(len(units))}
for aligned in (False, True):
    print("aligned locks" if aligned else "locks as they are"); known = {}
    for name in passes:
        rows = load(name, aligned); own = lambda unit: not unit["pkg_id"].startswith("registry+")
        shared = [unit for key, unit in rows.items() if key in known]
        print(f"  pass {name}: {len(rows)} units, {len(shared)} in an earlier pass; own crates {sum(map(own, rows.values()))}, shared {sum(map(own, shared))}")
        known.update(rows)
