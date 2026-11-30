"""Independent CPython oracle of part records: the plain merge of the slices of the global, facts and frontier parts, its digest, and per step of a random edit sequence which contributors must be derived, kept and dropped against the step before. Usage: oracle.py <out.json> <seed> <worlds>."""
import hashlib, json, random, sys

def canon(v): return json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
def sha(t): return hashlib.sha256(t.encode("utf-8")).hexdigest()
def hid(v): return sha(canon(v))

def unique(items, key):
    seen = {}
    for item in items: seen[key(item)] = item
    return [seen[k] for k in sorted(seen)]

def merge_global(slices):
    nodes, edges, unavailable = {}, [], []
    for _, s in slices:
        nodes.update(s.get("externalNodes", {})); edges += s.get("edges", []); unavailable += s.get("unavailable", [])
    return {"version": 1, "externalNodes": {k: nodes[k] for k in sorted(nodes)}, "edges": unique(edges, canon), "unavailable": unique(unavailable, lambda r: r.get("root", "") + "\0" + canon(r))}

def merge_facts(slices):
    owners = [n for n, _ in slices]; rows = {}
    for at, (_, lst) in enumerate(slices):
        for r in lst:
            k = canon([r["kind"], r["path"], r.get("fact")]); e = rows.setdefault(k, ({"kind": r["kind"], "path": r["path"], "fact": r.get("fact")}, set())); e[1].add(at)
    keys = sorted(rows); classes = {}
    for at, k in enumerate(keys):
        own = tuple(sorted(rows[k][1])); classes.setdefault(own, []).append(at)
    return {"owners": owners, "rows": [rows[k][0] for k in keys], "classes": [{"o": list(o), "r": classes[o]} for o in sorted(classes, key=lambda o: (len(o), o))]}

def merge_frontier(slices):
    d, m, c = [], [], 0
    for _, s in slices:
        d += s.get("directories", []); m += s.get("members", []); c = max(c, s.get("capturedAt", 0))
    return {"version": 1, "directories": unique(d, canon), "members": unique(m, canon), "capturedAt": c}

MERGE = {"global": merge_global, "facts": merge_facts, "frontier": merge_frontier}

def slice_of(rng, part, name):
    if part == "global":
        s = {}
        if rng.random() < .7: s["externalNodes"] = {"npm:%s" % rng.choice("abcdé"): {"v": rng.randint(0, 3)} for _ in range(rng.randint(0, 3))}
        if rng.random() < .7: s["edges"] = [{"source": rng.choice("abc"), "target": "npm:" + rng.choice("abcdé"), "type": rng.choice(["static", "implicit"])} for _ in range(rng.randint(0, 4))]
        if rng.random() < .4: s["unavailable"] = [{"root": "r/%d" % rng.randint(0, 5), "source": name, "why": rng.choice(["parse", "dangling"])}]
        return s
    if part == "facts":
        return [{"kind": rng.choice(["digest", "exists", "readdir"]), "path": "p/%d/%s" % (rng.randint(0, 9), rng.choice("aüb")), "fact": rng.choice([None, 1, "x", {"b": 2, "a": [1, None]}])} for _ in range(rng.randint(0, 6))]
    return {"directories": [["d/%d" % rng.randint(0, 6), rng.randint(0, 3)] for _ in range(rng.randint(0, 3))], "members": ["m/%d" % rng.randint(0, 8) for _ in range(rng.randint(0, 4))], "capturedAt": rng.randint(0, 50)}

def owner_digests(slices):
    out = {}
    for n, lst in slices: out[n] = sha(canon(sorted({sha(canon([r["kind"], r["path"], r.get("fact")])) for r in lst})))
    return out

def world(rng, part):
    pool = ["c%d-%s" % (i, "".join(rng.choice("abç/-") for _ in range(rng.randint(0, 3)))) for i in range(rng.randint(3, 10))]
    state = {n: slice_of(rng, part, n) for n in rng.sample(pool, rng.randint(2, len(pool)))}
    steps, before = [], None
    for _ in range(rng.randint(3, 6)):
        for _ in range(rng.randint(0, 3)):
            op = rng.choice(["add", "drop", "edit", "same"]); name = rng.choice(pool)
            if op == "add" and name not in state: state[name] = slice_of(rng, part, name)
            elif op == "drop" and name in state and len(state) > 1: del state[name]
            elif op == "edit" and name in state: state[name] = slice_of(rng, part, name)
        digests = {n: hid(s) for n, s in state.items()}
        slices = sorted(state.items())
        step = {"slices": dict(state), "digests": digests, "value": hid(MERGE[part](slices)), "derive": sorted(n for n in digests if before is None or before.get(n) != digests[n]), "drop": sorted(n for n in (before or {}) if n not in digests)}
        if part == "facts": step["ownerDigests"] = owner_digests(slices)
        steps.append(step); before = digests
    return {"part": part, "steps": steps}

if __name__ == "__main__":
    rng = random.Random(int(sys.argv[2])); worlds = []
    for _ in range(int(sys.argv[3])):
        for part in ["global", "facts", "frontier"]: worlds.append(world(rng, part))
    json.dump({"worlds": worlds}, open(sys.argv[1], "w"), ensure_ascii=False)
