"""Check the required case projection in complete EN 1993 fixtures."""
import collections
import json
from pathlib import Path

from jsonschema import Draft202012Validator
from referencing import Registry
from referencing.jsonschema import DRAFT202012

family = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = family / "🧪️tests/🧫️fixtures"
facet_names = {"before": "📸️snapshot", "after": "📸️snapshot", "diff": "🔺️diff"}
schemas = {kind: json.loads((family / "🧬️schema" / kind / "🔣️.json").read_text())
           for kind in set(facet_names.values())}
registry = Registry().with_resources((d["$id"], DRAFT202012.create_resource(d)) for d in schemas.values())
validators = {}
for kind, d in schemas.items():
    assert "cases" in d["required"]
    validators[kind] = Draft202012Validator({
        "type": "object", "required": ["cases"],
        "properties": {"cases": d["properties"]["cases"]}, "$defs": d["$defs"],
    }, registry=registry)

checked = collections.Counter()
missing = collections.Counter()
invalid = collections.Counter()
invalid_shapes = collections.Counter()
for name, kind in facet_names.items():
    for path in fixture.rglob(f"*.{name}.json"):
        doc = json.loads(path.read_text())
        if not isinstance(doc, dict) or not {"loadCases", "members", "materials"} <= doc.keys():
            continue
        checked[name] += 1
        if "cases" not in doc:
            missing[name] += 1
        else:
            errors = list(validators[kind].iter_errors(doc))
            if errors:
                invalid[name] += 1
                invalid_shapes[(name, type(doc["cases"]).__name__, bool(doc["cases"]))] += 1
print("EN 1993 case fixture counts", dict(checked), "missing required fields", dict(missing))
print("Invalid case fixture counts", dict(invalid), dict(invalid_shapes))
raise SystemExit(bool(missing or invalid))
