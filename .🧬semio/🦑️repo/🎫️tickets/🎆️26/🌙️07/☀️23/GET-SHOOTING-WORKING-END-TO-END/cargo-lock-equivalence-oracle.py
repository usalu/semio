import json
from pathlib import Path
import re
import sqlite3
import sys
import subprocess
import tomllib

def projection(document, root):
    identity = lambda row: (row["name"], row["version"], row.get("source"))
    rows = {identity(row): row for row in document["package"]}
    if len(rows) != len(document["package"]):
        raise ValueError("duplicate locked package")
    def resolve(name, version=None, source=None, only_local=False):
        candidates = [
            key for key in rows
            if key[0] == name and (version is None or key[1] == version)
            and (source is None or key[2] == source) and (not only_local or key[2] is None)
        ]
        if len(candidates) != 1:
            raise ValueError("ambiguous dependency")
        return candidates[0]
    with sqlite3.connect(":memory:") as db:
        db.execute("create table edge (source text, destination text)")
        for key, row in rows.items():
            for dependency in row.get("dependencies", []):
                match = re.fullmatch(r"([^ ]+)(?: ([^ ()]+))?(?: \((.+)\))?", dependency)
                if match is None:
                    raise ValueError("malformed dependency")
                try:
                    destination = resolve(*match.groups())
                except ValueError:
                    destination = None
                db.execute("insert into edge values (?, ?)", (json.dumps(key), json.dumps(destination)))
        reached = {tuple(json.loads(row[0])) for row in db.execute(
            "with recursive reached(id) as (select ? union select edge.destination from edge join reached on edge.source=reached.id) select id from reached",
            (json.dumps(resolve(root, only_local=True)),),
        )}
        payload = {}
        for key in reached:
            row = rows[key]
            edges = tuple(sorted(link[0] for link in db.execute("select destination from edge where source=?", (json.dumps(key),))))
            payload[key] = (row.get("checksum"), edges)
        return payload

def main():
    directory = Path(sys.argv[1])
    fixtures = json.loads((directory / "🧪️tests/🔣️.json").read_text())
    matrix = []
    for case in fixtures:
        entries = []
        for side in ("reference", "candidate"):
            try:
                entries.append(tomllib.loads(case[side]))
            except ValueError:
                entries.append(None)
        matrix.append(entries)
    schema = json.dumps(str(directory / "🔣️schema.json"))
    validate = f'''import Ajv from "ajv";
const validate = new Ajv().compile(await Bun.file({schema}).json());
const matrix = await new Response(Bun.stdin.stream()).json();
console.log(JSON.stringify(matrix.map(pair => pair.map(value => validate(value)))));'''
    result = subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--", "-e", validate],
        input=json.dumps(matrix), text=True, capture_output=True, check=True,
    )
    lines = [line for line in result.stdout.splitlines() if line.startswith("[[")]
    if len(lines) != 1:
        raise ValueError(f"Expected just one schema validation result: {result.stdout}")
    validity = json.loads(lines[0])
    for case, (reference, candidate), (valid_reference, valid_candidate) in zip(fixtures, matrix, validity, strict=True):
        equivalent = False
        if valid_reference and valid_candidate:
            try:
                equivalent = projection(reference, "picture") == projection(candidate, "picture")
            except (ValueError, KeyError, TypeError):
                pass
        assert equivalent == case["equivalent"], case["label"]
    print(f"{len(fixtures)} cases verified by tomllib, Ajv and SQLite")

if __name__ == "__main__":
    main()
