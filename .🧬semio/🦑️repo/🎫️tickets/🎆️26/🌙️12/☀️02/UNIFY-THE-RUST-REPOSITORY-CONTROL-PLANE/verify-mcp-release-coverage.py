"""🔎 Compare exact release MCP coverage with the independent SQLite JSON oracle."""
import argparse
import hashlib
import json
from pathlib import Path
import sqlite3
import subprocess

MODULES = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
CATALOGUE = MODULES / "📚️library/🏗️build/⚙️operations/🔣️catalog.json"
POLICY = MODULES / "🔌️mcp/🖼️assets/🏗️build-surface.json"
NEUTRAL = MODULES / "🔌️mcp/🧪️tests/🧫️fixtures/build-coverage.json"
QUERY = """
WITH
  operations AS (
    SELECT CAST(key AS INTEGER) AS position, value AS row
    FROM json_each(:catalogue, '$.operations')
  ),
  candidates(position, child_position, operation, child) AS (
    SELECT o.position, -1, o.row ->> '$.name', ''
    FROM operations AS o
    WHERE coalesce(json_array_length(o.row, '$.subcommands'), 0) = 0
    UNION ALL
    SELECT o.position, CAST(c.key AS INTEGER), o.row ->> '$.name', c.value ->> '$.name'
    FROM operations AS o, json_each(o.row, '$.subcommands') AS c
  ),
  decisions(operation, child) AS (
    SELECT value ->> '$.operation', coalesce(value ->> '$.subcommand', '')
    FROM json_each(:policy, '$.tools')
    UNION
    SELECT value ->> '$.operation', coalesce(value ->> '$.subcommand', '')
    FROM json_each(:policy, '$.excluded')
    UNION
    SELECT 'fleet', 'run' WHERE json_type(:policy, '$.fleet') = 'object'
  )
SELECT CASE WHEN c.child = '' THEN c.operation ELSE c.operation || ' ' || c.child END
FROM candidates AS c
WHERE NOT EXISTS (
    SELECT 1 FROM decisions AS d
    WHERE d.operation = c.operation AND (d.child = '' OR d.child = c.child)
)
ORDER BY c.position, c.child_position;
"""


def missing(database, catalogue, policy):
    rows = database.execute(QUERY, {"catalogue": catalogue, "policy": policy})
    return [row[0] for row in rows]


def audit(database, root, expected, checker):
    catalogue = root / CATALOGUE
    policy = root / POLICY
    inputs = [path.read_bytes() for path in (catalogue, policy)]
    actual = missing(database, *(raw.decode("utf-8") for raw in inputs))
    if actual != expected:
        raise SystemExit(f"{root}: expected {expected!r}, found {actual!r}")
    if checker:
        rust = json.loads(subprocess.check_output([checker, catalogue, policy], timeout=15))
        if rust != actual:
            raise SystemExit(f"{root}: Rust {rust!r} disagrees with SQLite {actual!r}")
    return {"root": str(root), "missing": actual, "sha256": {
        str(path.relative_to(root)): hashlib.sha256(raw).hexdigest()
        for path, raw in zip((catalogue, policy), inputs)
    }}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixed", type=Path)
    parser.add_argument("--previous", type=Path)
    parser.add_argument("--missing", nargs="+", default=["stage lock", "stage cargo"])
    parser.add_argument("--native-checker", type=Path)
    args = parser.parse_args()
    with sqlite3.connect(":memory:") as database:
        corpus = json.loads((args.fixed / NEUTRAL).read_bytes())
        for case in corpus["cases"]:
            actual = missing(database, json.dumps(corpus["catalogue"]), json.dumps(case["policy"]))
            if actual != case["missing"]:
                raise SystemExit(f"Neutral mismatch: {actual!r} != {case['missing']!r}")
        result = {"neutralCases": len(corpus["cases"]), "sqlite": sqlite3.sqlite_version}
        result["fixed"] = audit(database, args.fixed, [], args.native_checker)
        if args.previous:
            result["previous"] = audit(database, args.previous, args.missing, args.native_checker)
        print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
