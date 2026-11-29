#!/usr/bin/env python3
"""⏪️ Independent oracle of the selection time-travel corpus (`🧫️fixtures/🧫️selection-time-travel/🔣️.json`).

The artifact (3d or 5d) is read from this file's location, so the 3d and 5d twins are byte-identical. With the
third-party `jsonschema` it validates the base, preview and replayed snapshots against the artifact snapshot schema and
every logged and replacement payload against its selection leaf schema. It then folds every edited log with the
independent second implementation beside it (`🧪️mutate-puzzle-<d>-1/🐍️.py`) and requires the corpus' preview (the state
right before the edited gesture plus the draft, nothing downstream) and replay (the fresh fold of the edited log) exactly.
Exits non-zero on the first disagreement; an optional argument names another corpus (negative controls).
"""
import importlib.util
import json
import pathlib
import sys
import types

import jsonschema
import referencing
import referencing.jsonschema

TESTS = pathlib.Path(__file__).resolve().parents[1]
SUBSET = TESTS.parent
ORACLE = next(TESTS.glob("*mutate-puzzle-*-1/🐍️.py"))


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def mutation_oracle():
    runner = types.ModuleType("semio_repo_test")
    runner.Adapter = type("Adapter", (), {"__init__": lambda self, *args: None, "oracle": lambda self, *args: self})
    runner.Outcome = lambda *args, **kwargs: None
    sys.modules["semio_repo_test"] = runner
    spec = importlib.util.spec_from_file_location("mutation_oracle", ORACLE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def schemas():
    found = {}
    for path in (SUBSET / "🧬️schema").rglob("🔣️.json"):
        document = load(path)
        if isinstance(document, dict) and "$id" in document:
            found[document["$id"]] = document
    return found


def kind_of(tag):
    return "".join("-" + character.lower() if character.isupper() else character for character in tag)


def main():
    corpus = load(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else TESTS / "🧫️fixtures" / "🧫️selection-time-travel" / "🔣️.json")
    known = schemas()
    registry = referencing.Registry().with_resources((identifier, referencing.Resource.from_contents(document, default_specification=referencing.jsonschema.DRAFT7)) for identifier, document in known.items())
    snapshot = next(document for document in known.values() if document.get("title", "").endswith("Snapshot") and document["$id"].endswith("/snapshot.json"))
    leaves = {document["properties"]["mutation"]["const"]: document for document in known.values() if document.get("properties", {}).get("mutation", {}).get("const")}
    oracle = mutation_oracle()
    failures = []
    for case in corpus["cases"]:
        for name in ("base", "preview", "replayed"):
            failures += [f"{case['id']}: {name} {error.message}" for error in jsonschema.Draft7Validator(snapshot, registry=registry).iter_errors(case[name])]
        for payload in case["log"] + [case["edit"]["replacement"]]:
            failures += [f"{case['id']}: payload {error.message}" for error in jsonschema.Draft7Validator(leaves[payload["mutation"]], registry=registry).iter_errors(payload)]
        fold = lambda scene, payload: oracle.apply_mutation(scene, kind_of(payload["mutation"]), {key: value for key, value in payload.items() if key != "mutation"})
        at, replacement = case["edit"]["at"], case["edit"]["replacement"]
        preview = case["base"]
        for payload in case["log"][:at] + [replacement]:
            preview = fold(preview, payload)
        replayed = case["base"]
        for index, payload in enumerate(case["log"]):
            replayed = fold(replayed, replacement if index == at else payload)
        if preview != case["preview"]:
            failures.append(f"{case['id']}: the oracle's preview differs from the corpus")
        if replayed != case["replayed"]:
            failures.append(f"{case['id']}: the oracle's replay differs from the corpus")
    for failure in failures:
        print("FAIL", failure)
    print(f"selection-time-travel oracle: {len(corpus['cases'])} cases, {len(failures)} failures")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
