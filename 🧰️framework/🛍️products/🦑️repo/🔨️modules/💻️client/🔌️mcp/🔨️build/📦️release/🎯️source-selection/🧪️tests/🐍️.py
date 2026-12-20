"""Reproduce the neutral release source decisions with sets and SHA-256."""

import hashlib
import json
from pathlib import Path, PurePosixPath
import unicodedata

fixture = json.loads(Path(__file__).with_name("🔣️.json").read_bytes())
sha = lambda text: hashlib.sha256(text.encode()).hexdigest()

for case in fixture["cases"]:
    selected = {path: sha(text) for path, text in fixture["files"].items()}
    physical = selected.copy()
    absent = set(fixture["absent"])
    units = {unit["id"]: sha(unit["generated"]) for unit in fixture["units"]}
    confirmed = units.copy()
    change = case["change"]
    missing = {
        "lock": "Cargo.lock",
        "metadata": "support/manifest.toml",
        "include": "support/runtime.txt",
    }.get(change)
    if missing:
        selected.pop(missing)
    if change == "absence":
        absent.clear()
    if change == "unit":
        units.pop("builder")
    if change == "case":
        absent.add("Src/extra")
    if change == "listing":
        physical["src/extra"] = sha("unrecorded")
    if change == "bytes":
        physical["src/child.rs"] = sha("changed after discovery")
    if change == "generated":
        confirmed["builder"] = sha("changed generated owner witness")

    declared = {path: sha(fixture["files"][path]) for path in fixture["declared"]}
    if change == "lock-digest":
        declared["Cargo.lock"] = sha("other settled lock")
    required = declared.keys() | set(fixture["metadataManifests"])
    static = {path for unit in fixture["units"] for path in unit["static"]}
    lookups = {path for unit in fixture["units"] for path in unit["inputs"]}
    paths = {str(parent) for path in selected.keys() | absent
             for parent in (PurePosixPath(path), *PurePosixPath(path).parents)}
    folded = {unicodedata.normalize("NFC", path).lower() for path in paths}
    complete = (
        required | static <= selected.keys()
        and all(selected.get(path) == digest for path, digest in declared.items())
        and lookups <= selected.keys() | absent | set(fixture["directories"])
        and selected == physical
        and units == confirmed
        and len(paths) == len(folded)
        and change not in {"external", "graph", "recipe"}
    )
    assert complete == case["selected"], case["name"]
    observation = {"name": case["name"], "selected": complete}
    if complete:
        directories = set(fixture["directories"])
        leaves = {path for path in selected
                  if not any(str(parent) in directories for parent in PurePosixPath(path).parents)}
        observation["closure"] = sorted(directories | leaves, key=str.encode)
        assert observation["closure"] == fixture["expectedClosure"]
    print(json.dumps(observation))
