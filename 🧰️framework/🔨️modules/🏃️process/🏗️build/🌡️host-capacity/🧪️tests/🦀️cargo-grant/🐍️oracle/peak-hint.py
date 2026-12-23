"""🏔️ Independent model of the peak hint a Cargo class is priced at: records are kept apart for metadata units (check, clippy) and linked units; a class naming one package takes the largest record of that kind over its dependency closure, every other class the largest over the packages of the lock of its own workspace, and without a record the default unit is charged. Also names the workspace directory of a command line. Prints the expected rows, or checks them with `--check`."""
import json
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
policy = json.loads((here.parent.parent.parent / "🦀️cargo-grant" / "🧬️schema" / "🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
fixture = json.loads((here.parent / "🧫️fixtures" / "peak-hint-lineage.json").read_text(encoding="utf-8"))
import posixpath

records = {(row["kind"], row["package"]): row["megabytes"] for row in fixture["records"]}


def package(lineage):
    if len(lineage) < 3:
        return None
    prefix = lineage[1] + ":"
    return lineage[2][len(prefix):] if lineage[2].startswith(prefix) and lineage[2] != prefix + "workspace" else None


def lock_edges():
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
    return edges


def closure(name, edges):
    seen, todo = {name}, [name]
    while todo:
        for dep in edges.get(todo.pop(), []):
            if dep not in seen:
                seen.add(dep)
                todo.append(dep)
    return seen


def expected(row):
    name = package(row["lineage"])
    kind = "metadata" if row["subcommand"] in policy["peakHints"]["metadataSubcommands"] else "linked"
    edges = lock_edges() if row.get("locked", True) else {}
    packages = closure(name, edges) if name is not None else set(edges)
    hint = max([records[kind, n] for n in packages if (kind, n) in records], default=None)
    unit = policy["subcommandUnitMegabytes"].get(row["subcommand"], policy["typicalUnitMegabytes"])
    per_job = max(row["declaredPerJobMegabytes"], unit, hint or 0)
    return {"hintMegabytes": hint, "perJobMegabytes": per_job, "minimumMegabytes": row["fixedMegabytes"] + per_job}


def directory(row):
    words = row["arguments"][: row["arguments"].index("--")] if "--" in row["arguments"] else row["arguments"]
    for index, word in enumerate(words):
        path = words[index + 1] if word == "--manifest-path" else word.partition("=")[2] if word.startswith("--manifest-path=") else None
        if path is not None:
            return posixpath.dirname(posixpath.join(row["cwd"], path))
    return row["cwd"]


wrong_directories = [row["name"] for row in fixture["manifests"] if directory(row) != row["directory"]]
if wrong_directories:
    sys.exit("differs: " + ", ".join(wrong_directories))
actual = [expected(row) for row in fixture["cases"]]
if "--check" in sys.argv:
    wrong = [row["name"] for row, got in zip(fixture["cases"], actual) if row["expected"] != got]
    print("consistent" if not wrong else "differs: " + ", ".join(wrong))
    sys.exit(1 if wrong else 0)
print(json.dumps(actual, indent=2))
