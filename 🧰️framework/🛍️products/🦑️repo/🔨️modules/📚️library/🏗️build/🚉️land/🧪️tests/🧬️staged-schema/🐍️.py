"""🧬️ Independent oracle of a staged land policy judged by the staged schema: reads the fixture next to it and the live policy and schema, validates with jsonschema and exits non-zero naming every case whose verdict differs."""
import copy, json, os, sys

from jsonschema import Draft7Validator

here = os.path.dirname(__file__)
live = lambda name: json.load(open(os.path.join(here, "..", "..", name), encoding="utf-8"))
policy, schema = live("🔣️.json"), live(os.path.join("🧬️schema", "🔣️.json"))
cases = json.load(open(os.path.join(here, "🔣️.json"), encoding="utf-8"))["cases"]


def valid(add, extra):
    """Whether the live policy plus `add` satisfies the live schema plus the extra top-level properties."""
    staged = copy.deepcopy(schema)
    staged["definitions"]["Policy"]["properties"].update(extra)
    return Draft7Validator({"definitions": staged["definitions"], "$ref": "#/definitions/Policy"}).is_valid({**policy, **add})


bad = [case["name"] for case in cases if valid(case["add"], case["schema"]) != case["valid"]]
print("\n".join(bad))
sys.exit(1 if bad else 0)
