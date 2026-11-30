"""🎭️ Oracle of the style schema: python-jsonschema validates documents against `semio.staffage-style/v1` and `semio.staffage/v2` without sharing code with ajv.

Input: the path of a JSON document written by the test: `schemas` {"main": path, "style": path} and `cases` [{name, target (a $defs name of the style schema or of the main schema, prefixed `main:`), document}].
Output: JSON {name: {"valid": bool, "errors": [first error paths]}}.
"""
import json
import sys

from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7


def main():
    with open(sys.argv[1], encoding="utf-8") as handle:
        job = json.load(handle)
    schemas = {}
    for key in ("main", "style"):
        with open(job["schemas"][key], encoding="utf-8") as handle:
            schemas[key] = json.load(handle)
    registry = Registry().with_resources([(schema["$id"], Resource.from_contents(schema, default_specification=DRAFT7)) for schema in schemas.values()])
    output = {}
    for case in job["cases"]:
        owner, name = ("main", case["target"][5:]) if case["target"].startswith("main:") else ("style", case["target"])
        validator = Draft7Validator({"$ref": f"{schemas[owner]['$id']}#/$defs/{name}"}, registry=registry)
        errors = sorted(validator.iter_errors(case["document"]), key=lambda error: list(map(str, error.path)))
        output[case["name"]] = {"valid": not errors, "errors": ["/".join(map(str, error.absolute_path)) + ": " + error.message[:120] for error in errors[:3]]}
    json.dump(output, sys.stdout, allow_nan=False)


if __name__ == "__main__":
    main()
