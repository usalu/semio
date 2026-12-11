"""Independently verify the authored EN 1993 source budget rows."""
import json
import sqlite3
from pathlib import Path

from jsonschema import Draft202012Validator

base = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching")
policy = json.loads((base / "🔣️policy.json").read_text())
schema = json.loads((base / "🧬️schema/🔣️.json").read_text())
source_boundary_schema = schema["properties"]["storage"]["properties"]["sourceBoundary"]

fixture = json.loads(Path(__file__).with_name("norm-schema-source-budgets.json").read_text())
boundary = policy["storage"]["sourceBoundary"]
assert {key: boundary[key] for key in fixture["default"]} == fixture["default"]
with sqlite3.connect(":memory:") as connection:
    rows = connection.execute("""
        SELECT observed.value ->> '$.packageName', assigned.value ->> '$.maxSourceBytes',
            observed.value ->> '$.observedBytes', assigned.value ->> '$.maxSourceFiles',
            assigned.value ->> '$.maxActiveLines'
        FROM json_each(?, '$.units') observed
        JOIN json_each(?, '$.unitLimits') assigned
            ON observed.value ->> '$.manifest' = assigned.value ->> '$.manifest'
            AND observed.value ->> '$.packageName' = assigned.value ->> '$.packageName'
            AND observed.value ->> '$.target' = assigned.value ->> '$.target'
            AND observed.value ->> '$.kind' = assigned.value ->> '$.kind'
        ORDER BY observed.key
    """, (json.dumps(fixture), json.dumps(boundary))).fetchall()
assert rows == [(r["packageName"], r["maxSourceBytes"], r["observedBytes"], 32, 4000) for r in fixture["units"]]
assert all(observed < limit for _, limit, observed, _, _ in rows)
keys = ("manifest", "packageName", "target", "kind")
identities = {tuple(unit[key] for key in keys) for unit in fixture["units"]}
limits = [limit for limit in boundary["unitLimits"] if tuple(limit[key] for key in keys) in identities]
Draft202012Validator({"$schema": schema["$schema"], **source_boundary_schema}).validate({**boundary, "unitLimits": limits})
print("Three exact EN 1993 limits passed independent JSON Schema and SQLite checks.")
