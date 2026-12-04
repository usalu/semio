"""Replays committed mutation vectors through the independent norm vocabulary engine without the test host (debug aid).

usage: replay-mutation-vector.py <subset-dir> <std> <kind-dir>...   (a vector directory name below 🧪️tests/🧫️fixtures/🧬️mutations)
"""
import copy, importlib.util, json, os, sys, types

ENGINE = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution"
stub = types.ModuleType("semio_repo_test")
stub.Adapter = stub.Outcome = stub.digest = object
sys.modules["semio_repo_test"] = stub
spec = importlib.util.spec_from_file_location("engine", ENGINE + "/🐍️.py")
engine = importlib.util.module_from_spec(spec)
sys.modules["engine"] = engine
spec.loader.exec_module(engine)
verbs = sys.modules["semio_norm_vocabulary_verbs"]


def declare(std):
    taxonomy = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v1/🔣️.json"
    rows = [row for row in json.load(open(taxonomy, encoding="utf-8"))["rows"] if row["artifact"].endswith(std)]
    verbs.declare_kinds(rows)
    return [row["kind"] for row in rows]


def unwrap(payload):
    (name, body), = payload.items() if len(payload) == 1 and isinstance(next(iter(payload.values())), dict) else (("", payload),)
    return name, body


def kebab(name):
    out = ""
    for ch in name:
        out += ("-" + ch.lower()) if ch.isupper() and out else ch.lower()
    return out


def snake_keys(value):
    return value


root, std, *vectors = sys.argv[1:]
kinds = declare(std)
subset_py = os.path.join(root, "🧪️tests", [d for d in os.listdir(os.path.join(root, "🧪️tests")) if "mutate" in d][0], "🐍️.py")
spec2 = importlib.util.spec_from_file_location("subset_adapter", subset_py)
subset_mod = importlib.util.module_from_spec(spec2)
sys.modules["🐍️"] = engine
spec2.loader.exec_module(subset_mod)
verbs.declare_settlers(getattr(subset_mod, "settle", None) and [subset_mod.settle] or [])
base = os.path.join(root, "🧪️tests", "🧫️fixtures", "🧬️mutations")
for vector in vectors:
    for fixture in sorted(os.listdir(os.path.join(base, vector))):
        d = os.path.join(base, vector, fixture)
        load = lambda n: json.load(open(os.path.join(d, "🔣️." + n + ".json"), encoding="utf-8"))
        before, mutation, after = load("before"), load("mutation"), load("after")
        if load("outcome").get("status") != "applied":
            continue
        name, body = unwrap(mutation) if len(mutation) == 1 else (mutation.get("mutation"), {k: v for k, v in mutation.items() if k != "mutation"})
        kind = kebab(name)
        try:
            got = verbs.apply_mutation(copy.deepcopy(before), kind, body)
            ok = got == after
            print(vector, fixture, kind, "APPLY", "ok" if ok else "DIFF")
            if not ok:
                def diff(a, b, p=""):
                    if type(a) != type(b): print("   ", p, "TYPE", str(a)[:60], "|", str(b)[:60]); return
                    if isinstance(a, dict):
                        for k in sorted(set(a) | set(b)):
                            if k not in a: print("   ", p + "/" + k, "missing in got")
                            elif k not in b: print("   ", p + "/" + k, "extra in got")
                            else: diff(a[k], b[k], p + "/" + k)
                    elif isinstance(a, list):
                        if len(a) != len(b): print("   ", p, "LEN", len(a), len(b))
                        for i, (x, y) in enumerate(zip(a, b)): diff(x, y, p + "[%d]" % i)
                    elif a != b: print("   ", p, "got", str(a)[:60], "want", str(b)[:60])
                diff(got, after)
            if fixture == "✅apply":
                inv = verbs.inverse_mutation(kinds, copy.deepcopy(before), kind, body)
                cur = copy.deepcopy(got)
                for ik, ib in inv:
                    cur = verbs.apply_mutation(cur, ik, ib, engine.derived_view(before))
                print("   inverse", [i[0] for i in inv], "restores" if cur == before else "FAILS")
        except Exception as e:
            print(vector, fixture, kind, "EXC", type(e).__name__, str(e)[:160])
