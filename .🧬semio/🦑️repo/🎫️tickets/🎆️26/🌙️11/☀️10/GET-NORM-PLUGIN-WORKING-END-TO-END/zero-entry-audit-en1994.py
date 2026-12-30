"""🕳️ Zero test of the EN 1994 outcome oracle: sets each entered number to 0 and empties each list, one at a time, and prints every row that improves or vanishes without a row that names the gap.
usage: zero-entry-audit-en1994.py <subset folder ✳️any> <result.json>; reads the documents only."""
import collections, copy, importlib.util, json, pathlib, signal, sys

ROOT = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("live", ROOT / "🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
sys.modules["live"] = oracle
spec.loader.exec_module(oracle)
SCHEMA = json.loads((ROOT / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf8"))
RANK = {"fail": 3, "unverifiedBasis": 2, "warning": 1, "pass": 0, "info": 0, "notApplicable": 0}


def leaves(node, path=()):
    if isinstance(node, dict):
        for key, value in node.items():
            yield from leaves(value, path + (key,))
    elif isinstance(node, list):
        if node and path[0] in ("beams", "columns", "slabs", "studs"):
            yield path, []
        for index, value in enumerate(node):
            yield from leaves(value, path + (index,))
    elif isinstance(node, (int, float)) and not isinstance(node, bool) and node != 0:
        yield path, type(node)(0)


def bound(path):
    node = SCHEMA
    for key in path:
        if "$ref" in node:
            node = SCHEMA["$defs"][node["$ref"].rsplit("/", 1)[1]]
        node = node["items"] if isinstance(key, int) else node["properties"][key]
    return ">0" if "exclusiveMinimum" in node else ">=0" if "minimum" in node else "list" if node.get("type") == "array" else "free"


def rows(document):
    return {c["id"]: (c["status"], c["utilization"]) for c in oracle.evaluate(document)["checks"]}


def late(*_):
    raise TimeoutError


signal.signal(signal.SIGALRM, late)
found, crashes, tried = {}, collections.Counter(), set()
files = sorted((ROOT / "🧪️tests/🧫️fixtures/📄️oracle-documents").glob("*/🔣️.json"))
for file in files:
    document, seen = json.loads(file.read_text(encoding="utf8")), collections.Counter()
    base = rows(document)
    for path, empty in leaves(document):
        limit, field = bound(path), ".".join("[]" if isinstance(k, int) else k for k in path)
        seen[field] += 1
        if limit == ">0" or seen[field] > 3 or path[0] == "placements":
            continue
        tried.add(field)
        changed = copy.deepcopy(document)
        node = changed
        for key in path[:-1]:
            node = node[key]
        node[path[-1]] = empty
        signal.alarm(60)
        try:
            now = rows(changed)
        except Exception as error:
            crashes[(field, type(error).__name__, str(error)[:50])] += 1
            continue
        finally:
            signal.alarm(0)
        noted = sorted(k for k, v in now.items() if RANK[v[0]] >= 2 and RANK[v[0]] > RANK[base.get(k, ("pass", 0))[0]])
        for key, (state, use) in base.items():
            after = now.get(key)
            if after and RANK[after[0]] >= 2 and after[0] == "unverifiedBasis" and ".input." not in key and after[1] >= use - 1e-9:
                continue
            kind = "vanishes" if after is None else "better" if after[1] < use - 1e-9 else None
            if kind:
                entry = found.setdefault((limit, field, key.rsplit(".", 1)[0], kind), [0, 0, None])
                entry[0] += 1
                entry[1] += bool(noted)
                entry[2] = entry[2] or [file.parent.name, state, round(use, 3), after and [after[0], round(after[1], 3)], noted[:3]]
    print(file.parent.name, file=sys.stderr, flush=True)
pathlib.Path(sys.argv[2]).write_text(json.dumps([[*k, *v] for k, v in sorted(found.items())], ensure_ascii=False, indent=0), encoding="utf8")
print(len(files), "documents;", len(tried), "entries tried;", len(found), "pairs; crashes", dict(crashes))
for k, v in sorted(found.items()):
    print(*k, f"documents={v[0]} noted={v[1]}", v[2])
