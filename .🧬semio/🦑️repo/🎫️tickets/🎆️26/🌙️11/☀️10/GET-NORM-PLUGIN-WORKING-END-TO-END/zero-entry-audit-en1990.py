"""🕳️ Zero test of the EN 1990 oracle: every number of every committed document set to 0, one at a time; prints the checks that get better, vanish or become notApplicable. Usage: python zero-entry-audit-en1990.py <✳️any folder> <result.json>"""

import collections
import copy
import functools
import importlib.util
import json
import pathlib
import sys

base = pathlib.Path(sys.argv[1]).resolve()
spec = importlib.util.spec_from_file_location("live", base / "🔮️oracles/🚦️check-outcome/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
read = pathlib.Path.read_text
pathlib.Path.read_text = functools.lru_cache(maxsize=None)(lambda self, encoding="utf8": read(self, encoding=encoding))
RANK = {"fail": 3, "unverifiedBasis": 2, "warning": 1, "pass": 0, "info": 0, "notApplicable": 0}


def rows(document):
    values = oracle.evaluate(document)
    return {key: (oracle.STATUS[key], value) for key, value in values.items()}


def leaves(node, path=()):
    for key, value in node.items() if isinstance(node, dict) else enumerate(node) if isinstance(node, list) else ():
        yield from leaves(value, (*path, key))
    if isinstance(node, (int, float)) and not isinstance(node, bool) and node != 0:
        yield path


def documents():
    for path in sorted((base / "🧪️tests/🧫️fixtures").glob("*/*/🔣️.json")):
        document = json.loads(read(path, encoding="utf8"))
        if "members" in document and "permanents" in document:
            yield path.parent.name, document
    for path in sorted((base / "🖼️assets").glob("*/*/🗣️.dsl.semio")):
        yield path.parent.name, oracle.example_document(read(path, encoding="utf8"))


found, crashes, total = {}, collections.Counter(), 0
for name, document in documents():
    total += 1
    ids = {str(row["id"]) for table in document.values() if isinstance(table, list) for row in table if "id" in row}
    general = lambda key: ".".join("*" if part in ids else part for part in key.split("."))
    before = rows(document)
    for path in leaves(document):
        changed = copy.deepcopy(document)
        node = functools.reduce(lambda inner, step: inner[step], path[:-1], changed)
        node[path[-1]] = type(node[path[-1]])(0)
        field = ".".join("[]" if isinstance(step, int) else step for step in path)
        try:
            after = rows(changed)
        except Exception as error:
            crashes[field, type(error).__name__, str(error)[:60]] += 1
            continue
        louder = sorted({general(key) for key, (status, _) in after.items() if RANK[status] >= 2 and RANK[status] > RANK.get(before.get(key, ("pass",))[0], 0)})
        for key, (status, value) in before.items():
            now = after.get(key)
            kind = "vanishes" if now is None else "notApplicable" if now[0] == "notApplicable" != status else "softer" if RANK[now[0]] < RANK[status] else "lower" if now[1] < value - 1e-9 else None
            if kind:
                entry = found.setdefault((field, general(key), kind), {"count": 0, "silent": 0, "example": None, "louder": louder})
                entry["count"] += 1
                entry["silent"] += not louder
                if entry["example"] is None or not louder and entry["louder"]:
                    entry.update(example=(name, ".".join(map(str, path)), status, round(value, 3), now and (now[0], round(now[1], 3))), louder=louder)
json.dump([[*key, value] for key, value in found.items()], open(sys.argv[2], "w"), ensure_ascii=False)
print(total, "documents,", len(found), "pairs, crashes", dict(crashes))
for only in (True, False):
    print("## SILENT" if only else "## ANOTHER ROW REPORTS")
    fields = collections.defaultdict(list)
    for (field, key, kind), entry in sorted(found.items()):
        if bool(entry["silent"]) == only:
            fields[field].append((key.replace("en1990.", ""), kind, entry))
    for field, items in fields.items():
        print(field, "" if only else "-> " + ", ".join(items[0][2]["louder"][:3]))
        for key, kind, entry in items[: 9 if only else 0]:
            print("   ", key, kind, entry["silent"], entry["example"][0], entry["example"][2:])
