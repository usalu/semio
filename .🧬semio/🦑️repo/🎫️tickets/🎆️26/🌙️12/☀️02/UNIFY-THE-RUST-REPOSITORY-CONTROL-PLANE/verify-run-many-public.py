"""🚪️ Verify the public task argument handler and the actual framed planner in one executable."""

import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("arguments", type=Path)
    parser.add_argument("planner", type=Path)
    operation = parser.add_mutually_exclusive_group()
    operation.add_argument("--single", action="store_true")
    operation.add_argument("--exec", action="store_true")
    args = parser.parse_args()
    command = "exec" if args.exec else "run" if args.single else "run-many"
    handler = "run_many_request::" + {"run": "try_run_single", "run-many": "try_run", "exec": "try_exec"}[command]
    grammar = json.loads(args.arguments.read_bytes())
    planner = json.loads(args.planner.read_bytes())

    def run(words, source=None):
        return subprocess.run(
            [args.binary, *words], input=None if source is None else json.dumps(source).encode(),
            cwd=args.checkout, env={**os.environ, "SEMIO_REPO_PROFILE": "1"}, capture_output=True, timeout=5,
        )

    request = run(["--lang=en", "doctor", "--build-routes", "--json"])
    assert request.returncode == 0
    door = next(row for row in json.loads(request.stdout)["operations"] if row["operation"] == command)
    assert door["nativeHandlers"] == [handler]
    refusals = 0
    for language in ("en", "de"):
        for row in grammar["refused"]:
            if args.single and ":" not in row["arguments"][0]:
                continue
            result = run([f"--lang={language}", command, *row["arguments"]])
            assert (result.returncode, result.stdout) == (1, b""), row
            diagnostic = result.stderr.decode()
            assert diagnostic.splitlines()[0] == "error: " + row["error"], diagnostic
            assert handler in diagnostic and "door.runtime" not in diagnostic, diagnostic
            refusals += 1

    def wire(document, operation, graph):
        return run(["--project-build-graph-v1"], {"version": 1, "operation": operation, "graph": graph, "request": document})

    if args.exec:
        owners = planner["execSelection"]["owners"]
        for row in grammar["accepted"]:
            wanted = row["request"]
            ordinary = {"version": 1, "operation": "exec-plan", "owners": owners, "projects": wanted["projects"], "exclude": wanted["exclude"]}
            original = {"version": 1, "operation": "exec-argv", "owners": owners, "argv": row["arguments"], "dryRun": wanted["dryRun"]}
            expected = run(["--project-build-graph-v1"], ordinary)
            actual = run(["--project-build-graph-v1"], original)
            assert expected.returncode == actual.returncode == 0, (row, expected.stderr, actual.stderr)
            reply = json.loads(actual.stdout)
            assert reply["execution"]["forwarded"] == wanted["args"]
            assert {"version": reply["version"], "plan": reply["execution"]["plan"]} == json.loads(expected.stdout)
            competing = run(["--project-build-graph-v1"], {**original, "projects": ["injected"]})
            assert (competing.returncode, competing.stdout) == (2, b"")
            unexpected = run(["--project-build-graph-v1"], {**original, "dryRun": not original["dryRun"]})
            assert (unexpected.returncode, unexpected.stdout) == (75, b"")
        print(json.dumps({"publicRefusals": refusals, "workerComparisons": len(grammar["accepted"]), "sha256": hashlib.sha256(args.binary.read_bytes()).hexdigest()}))
        return
    graph = planner["graph"]
    comparisons = 0
    rows = planner["runManyExecution"]
    if args.single:
        rows = [
            {"argv": [command, *row["arguments"]], "forwarded": row["request"]["args"], "request": {
                **{name: value for name, value in row["request"].items() if name != "task"},
                "selection": {"operation": command, "task": row["request"]["task"]},
            }}
            for row in grammar["accepted"]
        ]
    for row in rows:
        ordinary = {
            "excludeDependencies": False, **row["request"], "args": row.get("forwarded", []),
            "projectOrder": ["app", "bridge", "lib", "other"],
            "targetOrder": ["test", "watch", "locked", "compile", "lint-css", "lint-js", "check", "loop-a", "loop-b"],
        }
        selection = {"operation": command + "-argv", "argv": row["argv"][1:]}
        if "mode" in ordinary["selection"]:
            selection["mode"] = ordinary["selection"]["mode"]
        argv = {key: value for key, value in ordinary.items() if key != "configuration"}
        argv["selection"] = selection
        argv["args"] = []
        argv["excludeDependencies"] = False
        for operation in ("dry-run", "task-execution-plan"):
            expected, actual = wire(ordinary, operation, graph), wire(argv, operation, graph)
            assert actual.returncode == expected.returncode, (row, operation, actual.stderr, expected.stderr)
            if actual.returncode == 0:
                left, right = json.loads(actual.stdout), json.loads(expected.stdout)
                if operation == "task-execution-plan":
                    assert left["execution"].pop("forwarded") == row.get("forwarded", [])
                assert left == right, (row, operation)
            else:
                assert actual.returncode == 75 and not actual.stdout and not actual.stderr
            if args.single:
                invalid = wire({**argv, "args": ["secondary"]}, operation, graph)
                assert (invalid.returncode, invalid.stdout, invalid.stderr) == (75, b"", b"")
            comparisons += 1
    print(json.dumps({"publicRefusals": refusals, "workerComparisons": comparisons, "sha256": hashlib.sha256(args.binary.read_bytes()).hexdigest()}))


if __name__ == "__main__":
    main()
