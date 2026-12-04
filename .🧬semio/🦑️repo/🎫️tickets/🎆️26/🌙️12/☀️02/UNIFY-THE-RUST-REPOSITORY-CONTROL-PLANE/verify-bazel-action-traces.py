import argparse
import json
import re
import runpy
from pathlib import Path


LIBRARY = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library")
BAZEL = LIBRARY / "🏗️build/🔧️tools/🏗️bazel"
SCOPE = BAZEL / "🎬️scopes/🔣️.json"
ENTRY = BAZEL / "🎬️executor/🟦️.ts"
ORACLE = BAZEL / "🎬️executor/🧪️tests/🐍️oracle/🐍️.py"
CORPUS = BAZEL / "🎬️scopes/🧪️tests/🔣️.json"
PRODUCER = LIBRARY / "🔍️discovery/🕸️runtime/🧪️tests/🏗️build-producer/🧫️fixtures/🔣️.json"
FIELDS = ("command", "workerKind", "executionKind", "semioKind", "owner")
KINDS = {"m": "modules", "r": "reads", "p": "physical"}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("traces", type=Path)
    parser.add_argument("--update", action="store_true")
    args = parser.parse_args()
    table = json.loads(SCOPE.read_text())
    corpus = json.loads(CORPUS.read_text())
    producer = json.loads(PRODUCER.read_text())
    row = next(scope for scope in table["scopes"] if scope["id"] == "executor-command")
    classes = {tuple(item["select"][key] for key in FIELDS): item for item in row["classes"]}
    selected = {
        case["target"]: ("action", case["workerKind"], "command", case["semioKind"], "none")
        for case in producer["scopeActions"]
    }
    assert set(selected.values()) == set(classes)
    walk = runpy.run_path(str(ORACLE))["closure"]
    closure = walk(str(ENTRY.absolute()), [str(Path(path).absolute()) for path in row["roots"]])
    closure.update(str(Path(path).absolute()) for path in row["leaves"])
    assert len(closure) <= corpus["maximumFiles"], len(closure)
    sources = {Path(path).relative_to(Path.cwd()).as_posix() for path in closure}
    observed = {key: {"processes": 0, **{name: set() for name in KINDS.values()}} for key in classes}
    targets, digests = set(), set()
    for path in sorted(args.traces.glob("*.trace")):
        header, *lines = path.read_text().splitlines()
        kind, payload = header.split(" ", 1)
        launch = json.loads(payload)
        assert kind == "s" and launch["entry"] == ENTRY.as_posix()
        assert Path(launch["argv"][0]).name == "implementation.executor-command.json"
        assert launch["argv"][1] == launch["sha256"]
        assert launch["argv"][2] in {"action", "work-action"}
        assert launch["files"] == len(closure) and re.fullmatch(r"[a-f0-9]{64}", launch["sha256"])
        digests.add(launch["sha256"])
        process_classes = set()
        files = {name: set() for name in KINDS.values()}
        for line in lines:
            kind, value = line.split(" ", 1)
            if kind == "a":
                record = json.loads(value)
                project, target, _mode = record["id"].split(":")
                key = tuple(record[field] for field in FIELDS)
                assert project == producer["project"] and key == selected[target]
                targets.add(target)
                process_classes.add(key)
            elif kind in KINDS:
                assert value in sources, (path, kind, value)
                files[KINDS[kind]].add(value)
        assert process_classes and files["modules"], path
        for key in process_classes:
            observed[key]["processes"] += 1
            for name in files:
                observed[key][name].update(files[name])
    assert targets == set(selected), set(selected) - targets
    assert len(digests) == 1, digests
    for key, evidence in observed.items():
        assert evidence["processes"] > 0
        classes[key]["traced"] = {
            "processes": evidence["processes"],
            **{name: sorted(evidence[name]) for name in KINDS.values()},
        }
    if args.update:
        SCOPE.write_text(json.dumps(table, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"scope": row["id"], "files": len(closure), "targets": sorted(targets), "sha256": next(iter(digests))}))


if __name__ == "__main__":
    main()
