"""🏔️ Independent model of the peak hint a Cargo class is priced at: the record of the package it names, else the largest record of the directory, and the per-job and minimum memory that follow, so a unit larger than the initial parent grant is met by a grant sized from the measured peaks. Prints the expected rows, or checks them with `--check`."""
import json
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
policy = json.loads((here.parent.parent.parent / "🦀️cargo-grant" / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
fixture = json.loads((here.parent / "🧫️fixtures" / "peak-hint-lineage.json").read_text(encoding="utf-8"))
records = {row["package"]: row["megabytes"] for row in fixture["records"]}


def package(lineage):
    if len(lineage) < 3:
        return None
    prefix = lineage[1] + ":"
    return lineage[2][len(prefix):] if lineage[2].startswith(prefix) and lineage[2] != prefix + "workspace" else None


def closure(name):
    edges, current, reading = {}, None, False
    for line in (l.strip() for l in fixture["lock"].splitlines()):
        if line == "[[package]]":
            current, reading = None, False
        elif line.startswith('name = "'):
            current = line[8:-1]
            edges.setdefault(current, [])
        elif line.startswith("dependencies = ["):
            reading = True
        elif reading and line == "]":
            reading = False
        elif reading and line.startswith('"'):
            edges[current].append(line[1:].split('"')[0].split(" ")[0])
    seen, todo = {name}, [name]
    while todo:
        for dep in edges.get(todo.pop(), []):
            if dep not in seen:
                seen.add(dep)
                todo.append(dep)
    return seen


def expected(row):
    name = package(row["lineage"])
    hint = max([records[n] for n in closure(name) if n in records], default=None) if name is not None else max(records.values())
    unit = policy["subcommandUnitMegabytes"].get(row["subcommand"], policy["typicalUnitMegabytes"])
    per_job = max(row["declaredPerJobMegabytes"], unit, hint or 0)
    return {"hintMegabytes": hint, "perJobMegabytes": per_job, "minimumMegabytes": row["fixedMegabytes"] + per_job}


actual = [expected(row) for row in fixture["cases"]]
if "--check" in sys.argv:
    wrong = [row["name"] for row, got in zip(fixture["cases"], actual) if row["expected"] != got]
    print("consistent" if not wrong else "differs: " + ", ".join(wrong))
    sys.exit(1 if wrong else 0)
print(json.dumps(actual, indent=2))
