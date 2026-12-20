"""Use the platform walk and pathlib to independently verify the subtree fixture."""

import json
import os
from pathlib import Path
import re
import tempfile

data = json.loads(Path(__file__).with_name("🔣️.json").read_bytes())
with tempfile.TemporaryDirectory(dir=os.environ["SEMIO_TEST_SUBTREE_FIXTURE_DIRECTORY"]) as base:
    root = Path(base)
    for path, text in data["files"].items():
        file = root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")
    for directory in data["directories"]:
        (root / directory).mkdir()
    if os.name != "nt":
        for path, target in data["links"].items():
            (root / path).symlink_to(root / target, target_is_directory=True)
    members = {root / "area" / file for suite in data["table"]["suites"] for file in suite["files"]}
    helpers = {root / "area" / file for file in data["table"]["helpers"]}

    def declared(file):
        if file in helpers or "🧫️fixtures" in file.parts:
            return False
        if file in members or file.name in {"🥒️.feature", "case_test.go"}:
            return True
        return (file.suffix == ".ts"
                and re.search(r"import.*\b(?:test|it|describe)\b.*(?:bun:test|vitest)", file.read_text(encoding="utf-8")))

    for case in data["cases"]:
        target = root / case["path"]
        if target.is_symlink() or not target.is_dir() or target.resolve() == root or not target.resolve().is_relative_to(root):
            decision = {"refusal": "boundary"}
        else:
            found = {str((Path(directory) / file).relative_to(root)).replace(os.sep, "/")
                     for directory, _, files in os.walk(target, followlinks=False)
                     for file in files if declared(Path(directory) / file)}
            decision = {"files": sorted(found, key=str.encode)}
        assert all(case[key] == value for key, value in decision.items()), (case["name"], decision)
        print(json.dumps({"name": case["name"], **decision}, ensure_ascii=False))

for case in data["arguments"]:
    tail = iter(case["args"])
    flags = set()
    operands = []
    for word in tail:
        if word == "--":
            operands.extend(tail)
        elif word.startswith("--"):
            flags.add(word)
        else:
            operands.append(word)
    expected = len(operands) == 1 and {"--subtree", "--dry-run"} <= flags and not flags & {"--affected", "--bail", "--remote-only"}
    assert expected == case["native"], case

for case in data["budget"]:
    within = all(case[key] >= minimum for key, minimum in
                 {"maximumEntries": 3, "maximumDirectories": 2, "maximumFiles": 2}.items())
    refusal = "unavailable" if case["cancelled"] else None if within else "too-wide"
    assert refusal == case["refusal"], case
    print(json.dumps({"name": case["name"], "refusal": refusal}))
