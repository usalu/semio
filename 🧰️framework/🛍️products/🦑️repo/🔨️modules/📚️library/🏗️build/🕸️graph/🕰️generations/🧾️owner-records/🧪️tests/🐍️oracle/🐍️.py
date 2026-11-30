"""Independent CPython oracle of owner records: record ids and stamps, the view of a pinned environment (newest record that holds), the verifier queue, the audit sample and the closure answer. Usage: oracle.py <out.json> <seed> <worlds> <components-oracle.py>."""
import hashlib, importlib.util, json, random, sys

def canon(v): return json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
def sha(t): return hashlib.sha256(t.encode("utf-8")).hexdigest()
def hid(v): return sha(canon(v))
def cpkey(s): return [ord(c) for c in s]

def load(path):
    spec = importlib.util.spec_from_file_location("components_oracle", path)
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module); return module

def build(c, env, row, rec, implementation, inference, seq, at, inputs=None):
    keys = rec["keys"]; digest = c.reads_digest(keys, env)
    return {"version": 1, "kind": "edges", "name": row[0], "id": hid([row[0], inference, inputs, implementation, digest]), "inference": inference, "inputs": inputs, "fragment": "f-" + row[0],
            "implementation": implementation, "keys": keys, "stamps": [sha(env.digest(k))[:12] for k in keys], "readsDigest": digest, "seq": seq, "at": at, "by": "oracle", "reads": rec["reads"], "row": row}

def holds_facts(r, facts): return facts is None or (facts.get(r["name"]) is not None and facts[r["name"]] == r["inputs"])

def view(c, env, heads, implementation, names, facts=None):
    chosen, stale, missing = [], [], []
    for name in sorted(set(names), key=cpkey):
        lst = sorted(heads.get(name, []), key=lambda r: (r["seq"], r["id"]), reverse=True)
        if not lst: missing.append(name); continue
        held = next((r for r in lst if r["implementation"] == implementation and c.reads_digest(r["keys"], env) == r["readsDigest"] and holds_facts(r, facts)), None)
        if held: chosen.append(held); continue
        top = lst[0]
        if top["implementation"] != implementation: moved = "implementation"
        elif c.reads_digest(top["keys"], env) == top["readsDigest"]: moved = "facts"
        else:
            now = [sha(env.digest(k))[:12] for k in top["keys"]]
            moved = next((k for k, a, b in zip(top["keys"], now, top["stamps"]) if a != b), top["keys"][0])
        stale.append({"name": name, "component": moved})
    return {"chosen": [r["id"] for r in chosen], "stale": stale, "missing": missing, "usable": len(chosen), "total": len(set(names)),
            "generation": hid([env.table(), implementation, [[r["name"], r["id"]] for r in chosen]]), "_chosen": chosen}

def scenario(c, env, heads, implementation, names, wanted, closure, facts=None):
    v = view(c, env, heads, implementation, names, facts); chosen = v.pop("_chosen")
    need = {s["name"] for s in v["stale"]} | set(v["missing"]); first = []
    for n in wanted:
        if n in need: need.discard(n); first.append(n)
    queue = first + [s["name"] for s in v["stale"] if s["name"] in need] + [n for n in v["missing"] if n in need]
    audit = [r["name"] for r in sorted(chosen, key=lambda r: (r["at"], cpkey(r["name"])))[:5]]
    held = {r["name"] for r in chosen}; blockers = sorted({n for n in closure if n not in held}, key=cpkey)
    return {"view": v, "queue": queue, "audit": audit, "closure": {"ready": not blockers, "blockers": blockers}, "wanted": wanted, "closureNames": closure, "facts": facts}

def run(seed, count, components):
    c = load(components); rng = random.Random(seed); out = []
    for w in c.run(seed, count):
        e1, e2 = c.Env(w["env1"]), c.Env(w["env2"]); heads = {}; names = [r["name"] for r in w["records"]]; inference = {}
        for at, rec in enumerate(w["records"]):
            row = e1.rows[rec["name"]]; inference[rec["name"]] = hid(["inference", rec["name"]])
            inputs = hid(["facts", rec["name"], "v1"]) if at % 2 == 0 else None
            first = build(c, e1, row, rec, "i1", inference[rec["name"]], 1, 1000 + at, inputs); heads[rec["name"]] = [first]
            if at % 3 == 0: heads[rec["name"]].append(build(c, e1, row, rec, "i2", inference[rec["name"]], 5, 2000 + at, inputs))
            if at % 7 == 0: heads[rec["name"]].insert(0, {**first, "seq": 0, "at": 10 + at})
        wanted = rng.sample(names, 4) + ["unknown-owner"]; closure = rng.sample(names, 6); extra = names + ["zz-new"]
        facts = {}
        for at, name in enumerate(names):
            if at % 4 == 0: facts[name] = hid(["facts", name, "v1"])
            elif at % 4 == 1: facts[name] = hid(["facts", name, "v2"])
            elif at % 4 == 3: facts[name] = hid(["facts", name, "v1"])
        out.append({"env1": w["env1"], "env2": w["env2"], "records": [r for lst in heads.values() for r in lst], "names": extra, "flagged": w["flagged"],
                    "scenarios": {k: scenario(c, env, heads, impl, extra, wanted, closure) for k, env, impl in
                                  [("pinned", e1, "i1"), ("edited", e2, "i1"), ("code", e1, "i3"), ("newer-code", e1, "i2"), ("edited-newer-code", e2, "i2")]} | {"facts": scenario(c, e1, heads, "i1", extra, wanted, closure, facts), "facts-edited": scenario(c, e2, heads, "i1", extra, wanted, closure, facts)}})
    return out

if __name__ == "__main__":
    data = run(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
    json.dump({"worlds": data}, open(sys.argv[1], "w"), ensure_ascii=False)
    print(json.dumps({"worlds": len(data), "records": sum(len(w["records"]) for w in data)}))
