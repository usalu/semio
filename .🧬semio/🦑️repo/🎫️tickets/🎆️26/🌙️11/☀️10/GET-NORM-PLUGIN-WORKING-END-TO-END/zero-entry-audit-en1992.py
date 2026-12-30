"""🕳️ Forgotten entries of EN 1992: sets one entry at a time to 0, empty or missing on every member and anchor of the example documents and lists the rows that get better or vanish without an open or failing row that names it.
Usage: python zero-entry-audit-en1992.py <subset folder> <out.json>. Registry verification is taken as given, so `unverifiedBasis` only means a missing entry. Entries that the input bounds of the Rust checks refuse at 0 are left out."""
import collections, copy, glob, importlib.util, json, re, signal, sys

ROOT, OUT = sys.argv[1], sys.argv[2]
spec = importlib.util.spec_from_file_location("live", ROOT + "/🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
sys.modules["live"] = oracle
spec.loader.exec_module(oracle)


class Everything:
    def __contains__(self, _):
        return True


oracle.FAMILIES._VERIFIED = Everything()
BOUNDS = open(ROOT + "/🧬️schema/💡️inferences/⚖️checks/🧾️input-bounds/🦀️.rs", encoding="utf8").read()
MEMBER = set(re.findall(r'\("(\w+)"', re.search(r'"RcMember",.*?&\[(.*?)\],', BOUNDS, re.S).group(1)))
ANCHOR = set(re.findall(r'\("(\w+)"', re.search(r'"Anchor",.*?&\[(.*?)\],', BOUNDS, re.S).group(1)))
NESTED = {"longitudinal[].diameter", "longitudinal[].aggregateSize", "bars[].diameter", "studRows[].spacingFirst", "studRows[].spacingRadial", "studRows[].diameter", "openings[].width", "openings[].depth", "stirrups.diameter", "punching.columnWidth", "prestress.area", "fire.axisDistance"}
RANK = {"fail": 3, "unverifiedBasis": 2, "warning": 1, "pass": 0, "info": 0, "notApplicable": 0}


class Slow(Exception):
    pass


def late(*_):
    raise Slow()


signal.signal(signal.SIGALRM, late)


def rows(doc):
    signal.alarm(25)
    try:
        return {r["id"]: (r.get("status") or ("fail" if r["utilization"] > 1 + 1e-9 else "pass"), r["utilization"]) for r in oracle.evaluate(doc)["checks"]}
    finally:
        signal.alarm(0)


def leaves(node, path=()):
    if isinstance(node, dict):
        if path:
            yield path, None
        for key, value in node.items():
            yield from leaves(value, path + (key,))
    elif isinstance(node, list):
        if node:
            yield path, []
        for index, value in enumerate(node):
            yield from leaves(value, path + (index,))
    elif isinstance(node, (int, float)) and not isinstance(node, bool) and node != 0:
        yield path, 0 if isinstance(node, int) else 0.0


def named(path):
    return ".".join("[]" if isinstance(q, int) else q for q in path).replace(".[]", "[]")


found, crash, tried, shapes = {}, collections.Counter(), collections.Counter(), set()
for file in sorted(glob.glob(ROOT + "/🧪️tests/🧫️fixtures/🚦️check-outcome/*/🔣️.json") + glob.glob(ROOT + "/🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")):
    document = json.load(open(file, encoding="utf8"))
    label = file.split("/")[-2]
    for table in ("members", "anchors"):
        for index, item in enumerate(document.get(table) or []):
            shape = json.dumps([document["annex"], {k: v for k, v in item.items() if not k.startswith("label") and k != "id"}], sort_keys=True).replace(item["id"], "*")
            if shape in shapes:
                continue
            shapes.add(shape)
            single = {**document, "members": [], "anchors": [], "cases": [], "placements": [], table: [item]}
            try:
                base = rows(single)
            except Exception as error:
                crash[(label, item["id"], "base", type(error).__name__)] += 1
                continue
            seen = collections.Counter()
            for path, empty in leaves(item):
                field = named(path)
                seen[field] += 1
                if seen[field] > 2 or field == "id" or field.startswith("label") or (field in (MEMBER if table == "members" else ANCHOR)) or (field in NESTED and empty == 0) or re.fullmatch(r"\w+\[\]", field):
                    continue
                kind = item.get("kind", "Anchor") if table == "members" else "Anchor"
                tried[(kind, field)] += 1
                changed = copy.deepcopy(single)
                node = changed[table][0]
                for q in path[:-1]:
                    node = node[q]
                node[path[-1]] = empty
                try:
                    now = rows(changed)
                except Slow:
                    crash[(kind, field, "slow")] += 1
                    continue
                except Exception as error:
                    crash[(kind, field, type(error).__name__ + " " + str(error)[:60])] += 1
                    continue
                noted = [k for k, v in now.items() if RANK[v[0]] >= 2 and RANK[v[0]] > RANK[base.get(k, ("pass", 0))[0]]]
                for key, (status, use) in base.items():
                    after = now.get(key)
                    if after and RANK[after[0]] >= 2:
                        continue
                    if after is None:
                        change = "vanishes"
                    elif after[0] == "notApplicable" and status != "notApplicable":
                        change = "notApplicable"
                    elif after[1] < use - 1e-9:
                        change = "better"
                    else:
                        continue
                    family = key.replace(item["id"], "*")
                    entry = found.setdefault((kind, field, family, change), [0, 0, None])
                    entry[0] += 1
                    entry[1] += bool(noted)
                    entry[2] = entry[2] or [label, item["id"], status, round(use, 4), after and after[0], after and round(after[1], 4), [n.replace(item["id"], "*") for n in noted][:3]]
    print(label, file=sys.stderr, flush=True)
json.dump([[*k, *v] for k, v in found.items()], open(OUT, "w"), ensure_ascii=False)
print("shapes", len(shapes), "entries tried", len(tried), "pairs", len(found), "crashes", dict(crash))
