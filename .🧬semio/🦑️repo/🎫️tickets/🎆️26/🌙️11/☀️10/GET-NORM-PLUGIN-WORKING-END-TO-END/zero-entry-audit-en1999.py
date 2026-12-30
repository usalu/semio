"""🕳️ Zero test of EN 1999: sets every entered number to 0, one at a time, and lists the oracle rows that improve or disappear. Run from the subset folder `✳️any` with the path of the JSON result; reads only."""
import collections, copy, glob, importlib.util, json, signal, sys

spec = importlib.util.spec_from_file_location("outcome", "🔮️oracles/🚦️check-outcome/🐍️.py")
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
module = m.base()
m.base = lambda: module
RANK = {"fail": 3, "unverifiedBasis": 2, "warning": 1, "pass": 0, "info": 0, "notApplicable": 0}
docs = sorted(set(glob.glob("🧪️tests/🧫️fixtures/🚦️check-outcome/*/🔣️.json") + glob.glob("🧪️tests/🧫️fixtures/🎪️showcase/**/*.json", recursive=True) + glob.glob("🖼️assets/*/*/🔣️.json")))


class Slow(Exception):
    pass


def late(*_):
    raise Slow()


signal.signal(signal.SIGALRM, late)


def rows(doc):
    return {r["id"]: (r["status"], r["utilization"]) for r in m.evaluate(copy.deepcopy(doc))["checks"]}


def leaves(node, path=()):
    if isinstance(node, (dict, list)):
        for key, value in node.items() if isinstance(node, dict) else enumerate(node):
            yield from leaves(value, path + (key,))
    elif isinstance(node, (int, float)) and not isinstance(node, bool) and node != 0:
        yield path


def ids_of(node):
    if isinstance(node, dict):
        return ({node["id"]} if isinstance(node.get("id"), str) else set()).union(*map(ids_of, node.values()), set())
    return set().union(*map(ids_of, node)) if isinstance(node, list) else set()


found, crash, noted = {}, collections.Counter(), collections.Counter()
used = 0
for path in docs:
    doc = json.load(open(path, encoding="utf-8"))
    if "members" not in doc:
        continue
    used += 1
    base, ids, count = rows(doc), ids_of(doc), collections.Counter()
    family = lambda row: ".".join("*" if part in ids else part for part in row.split("."))
    for leaf in leaves(doc):
        field = ".".join("[]" if isinstance(part, int) else part for part in leaf)
        count[field] += 1
        if count[field] > 3:
            continue
        zeroed = copy.deepcopy(doc)
        node = zeroed
        for part in leaf[:-1]:
            node = node[part]
        node[leaf[-1]] = type(node[leaf[-1]])(0)
        signal.alarm(6)
        try:
            now = rows(zeroed)
        except Slow:
            crash[field, "slow"] += 1
            continue
        except Exception as error:
            crash[field, type(error).__name__] += 1
            continue
        finally:
            signal.alarm(0)
        worse = any(RANK[v[0]] > RANK[base[k][0]] or v[1] > base[k][1] + 1e-9 for k, v in now.items() if k in base) or any(RANK[v[0]] >= 2 for k, v in now.items() if k not in base)
        noted[field] += worse
        for row, (status, u) in base.items():
            after = now.get(row)
            kind = "vanishes" if after is None else "notApplicable" if after[0] == "notApplicable" != status else "softer" if RANK[after[0]] < RANK[status] else "better" if after[0] != "fail" and after[1] < u - 1e-9 else None
            if kind:
                entry = found.setdefault((field, family(row), kind), [0, 0, None])
                entry[0] += 1
                entry[1] += not worse
                entry[2] = entry[2] or [path.split("/")[-2], status, round(u, 3), *(after and (after[0], round(after[1], 3)) or ())]
json.dump([[*k, *v] for k, v in found.items()], open(sys.argv[1], "w"), ensure_ascii=False)
print(used, "documents,", len(found), "pairs; crashes", dict(crash))
by = collections.defaultdict(list)
for (field, row, kind), (n, silent, example) in sorted(found.items()):
    by[field].append(f"{row.replace('en1999.', '')} {kind} {n}/{silent} {example[1:]}")
for field, entries in by.items():
    print(f"{field} | " + " ; ".join(entries[:6]) + (f" …+{len(entries) - 6}" if len(entries) > 6 else ""))
