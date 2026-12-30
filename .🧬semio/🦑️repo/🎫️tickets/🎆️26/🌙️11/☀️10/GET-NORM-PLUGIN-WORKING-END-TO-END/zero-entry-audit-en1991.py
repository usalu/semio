"""🕳️ Zero test of the EN 1991 outcome oracle: sets each entered number to 0, one at a time, and lists every row that improves or vanishes without another row naming the gap.
usage: zero-entry-audit-en1991.py <subset folder ✳️any> <result.json>; reads the documents only."""
import collections, copy, importlib.util, json, pathlib, signal, sys

ROOT = pathlib.Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("live", ROOT / "🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
sys.modules["live"] = oracle
spec.loader.exec_module(oracle)
SCHEMA = json.loads((ROOT / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf8"))
RANK = {"fail": 3, "unverifiedBasis": 2, "warning": 1, "pass": 0, "info": 0, "notApplicable": 0}


def leaves(node, path=()):
    """🍃 The path of every number other than 0."""
    if isinstance(node, dict):
        for key, value in node.items():
            yield from leaves(value, path + (key,))
    elif isinstance(node, list):
        for index, value in enumerate(node):
            yield from leaves(value, path + (index,))
    elif isinstance(node, (int, float)) and not isinstance(node, bool) and node != 0:
        yield path


def bound(path):
    """📏 The schema bound of a field: `>0` (0 is refused by the bounds list), `>=0` or `free`."""
    node = SCHEMA
    for key in path:
        while "$ref" in node:
            target = SCHEMA
            for part in node["$ref"].removeprefix("#/").split("/"):
                target = target[part]
            node = target
        for option in node.get("anyOf", node.get("oneOf", [])):
            if option.get("type") != "null":
                node = option
        node = node.get("items", {}) if isinstance(key, int) else node.get("properties", {}).get(key, {})
    return ">0" if "exclusiveMinimum" in node else ">=0" if "minimum" in node else "free"


def rows(document):
    status = {}
    values = {}
    result = oracle.evaluate(document, status, values)
    return {key: (status.get(key, "fail" if (value or 0) > 1.0 + 1e-9 else "pass"), value or 0.0, values.get(f"{key}.zero", [])) for key, value in result.items()}


def late(*_):
    raise TimeoutError


signal.signal(signal.SIGALRM, late)
found, crashes, named = {}, collections.Counter(), collections.Counter()
documents = sorted((ROOT / "🧪️tests/🧫️fixtures/🚦️check-outcome").glob("*/🔣️.json"))
for file in documents:
    document = json.loads(file.read_text(encoding="utf8"))
    if "windFaces" not in document:
        continue
    base, seen = rows(document), collections.Counter()
    for path in leaves(document):
        field = ".".join("[]" if isinstance(key, int) else key for key in path)
        seen[field] += 1
        if seen[field] > 2:
            continue
        changed = copy.deepcopy(document)
        node = changed
        for key in path[:-1]:
            node = node[key]
        node[path[-1]] = type(node[path[-1]])(0)
        signal.alarm(4)
        try:
            now = rows(changed)
        except Exception as error:
            crashes[(field, bound(path), type(error).__name__)] += 1
            continue
        finally:
            signal.alarm(0)
        noted = sorted(key for key, row in now.items() if (key in base and (RANK[row[0]] > RANK[base[key][0]] or row[1] > base[key][1] + 1e-9)) or (key not in base and RANK[row[0]] >= 3))
        for key, (state, use, _) in base.items():
            after = now.get(key)
            if after and path[-1] in after[2] and after[0] in ("unverifiedBasis", "fail"):
                named[field] += 1
                continue
            kind = "vanishes" if after is None else "notApplicable" if after[0] == "notApplicable" != state else "better" if after[1] < use - 1e-9 or RANK[after[0]] < RANK[state] else None
            if kind:
                entry = found.setdefault((bound(path), field, ".".join(key.split(".")[:3]), kind), [0, file.parent.name, state, round(use, 3), after and [after[0], round(after[1], 3)], noted[:3]])
                entry[0] += 1
pathlib.Path(sys.argv[2]).write_text(json.dumps([[*key, *value] for key, value in sorted(found.items())], ensure_ascii=False, indent=0), encoding="utf8")
print(len(documents), "documents;", len(found), "pairs; named by their row", dict(named), "; crashes", dict(crashes))
for limit in (">=0", "free", ">0"):
    grouped = collections.defaultdict(list)
    for (kind_bound, field, check, kind), value in sorted(found.items()):
        if kind_bound == limit:
            grouped[field].append(f"{check.removeprefix('en1991.')} {kind} {value[2]} {value[3]}->{value[4]} noted={value[5]}")
    print("##", limit, len(grouped), "fields")
    for field, lines in grouped.items():
        print(" ", field, "|", " ; ".join(lines) if limit != ">0" else len(lines))
