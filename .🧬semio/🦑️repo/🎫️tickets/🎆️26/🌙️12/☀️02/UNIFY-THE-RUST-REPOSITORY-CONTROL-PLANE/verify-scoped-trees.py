"""🌳 Compare public tree projections and timings on one independently walked checkout."""
import argparse
import fnmatch
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import time

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
cases = json.loads((ticket / "scoped-tree-cases.json").read_text())
parser = argparse.ArgumentParser()
parser.add_argument("before", type=Path)
parser.add_argument("after", type=Path, nargs="?")
args = parser.parse_args()
root = generated / "tr-siblings"

def write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")

def write_json(path, content):
    write(path, json.dumps(content))

def prepare():
    state = root / ".🧬semio/🦑️repo"
    write_json(root / "package.json", {"workspaces": []})
    write_json(root / "📋️project.json", {})
    write(root / ".gitignore", "\n".join(cases["ignore"]) + "\n")
    for path in cases["selected"]:
        write(root / path, "")
    for goal in cases["goals"]:
        write_json(state / "🎯️goals" / goal["id"] / "🎯️goal.json", {
            "title": goal["title"], "status": goal["status"], "dates": {"due": goal["due"]},
            "description": "", "prompt": "", "client": "codex", "llm": "",
        })
    for row in cases["tickets"]:
        write_json(state / "🎫️tickets/🎆️26/🌙️12/☀️02" / row["slug"] / "🎫️ticket.json", {
            key: value for key, value in row.items() if key != "slug"
        })
    link = root / "work/alpha/link.rs"
    if not link.is_symlink() and os.name != "nt":
        link.symlink_to("top.rs")
    marker = root / "work/sibling-179/59.rs"
    if not marker.exists():
        for index in range(180):
            parent = root / f"work/sibling-{index:03d}"
            parent.mkdir(exist_ok=True)
            for entry in range(60):
                (parent / f"{entry}.rs").touch()

def projection(scope):
    scope = scope.strip().replace("\\", "/").strip("/")
    if scope == ".":
        scope = ""
    expected = {"file": [], "folder": []}
    for path, dirs, files in os.walk(root, followlinks=False):
        dirs[:] = [name for name in dirs if not name.startswith(".") and name != "node_modules"]
        folder = Path(path).relative_to(root).as_posix()
        for name in files:
            candidate = Path(path) / name
            if candidate.suffix not in {".ts", ".tsx", ".py", ".cs", ".go", ".rs"} or candidate.is_symlink():
                continue
            relative = candidate.relative_to(root).as_posix()
            if any(fnmatch.fnmatchcase(relative, pattern) for pattern in cases["ignore"]):
                continue
            expected["file"].append(relative)
            expected["folder"].append(folder)
    return {kind: sorted(p for p in set(paths) if not scope or p == scope or p.startswith(scope + "/")) for kind, paths in expected.items()}

def nodes(value):
    stack = [value] if isinstance(value, dict) else list(value)
    while stack:
        node = stack.pop()
        yield node
        stack.extend(node.get("Children") or [])

def invoke(binary, command, language, fmt):
    start = time.monotonic_ns()
    run = subprocess.run([binary, "--repo", root, f"--lang={language}", *fmt, *command],
                         cwd=root, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(root.parent)},
                         capture_output=True, timeout=90)
    elapsed = (time.monotonic_ns() - start) / 1e6
    assert run.returncode == 0, (command, fmt, run.returncode, run.stderr.decode())
    return run.stdout, elapsed

prepare()
subjects = [p.resolve() for p in [args.before, args.after] if p]
results = {"subjects": {str(p): hashlib.file_digest(p.open("rb"), "sha256").hexdigest() if hasattr(hashlib, "file_digest") else hashlib.sha256(p.read_bytes()).hexdigest() for p in subjects}, "checks": 0}
for scope in cases["scopes"]:
    reference, elapsed = invoke(subjects[0], ["tree", "monorepo", "--scope", scope], "en", ["--json"])
    paths = {kind: sorted(n["Data"]["path"] for n in nodes(json.loads(reference)) if n["Kind"] == kind) for kind in ("file", "folder")}
    expected = projection(scope)
    assert paths == expected, (scope, paths, expected)
    results["checks"] += 1
    if args.after:
        observed, _ = invoke(subjects[1], ["tree", "monorepo", "--scope", scope], "en", ["--json"])
        assert observed == reference, (scope, len(observed), len(reference), hashlib.sha256(observed).hexdigest(), hashlib.sha256(reference).hexdigest())
        results["checks"] += 1
for scope in ["work/alpha", "work/alpha/top.rs", "work/Alpha"]:
    command = ["tree", "monorepo", "--scope", scope]
    reference, _ = invoke(subjects[0], command, "de", ["--json"])
    english, _ = invoke(subjects[0], command, "en", ["--json"])
    assert reference == english, (scope, reference, english)
    if args.after:
        observed, _ = invoke(subjects[1], command, "de", ["--json"])
        assert observed == reference, (scope, observed, reference)
    results["checks"] += 1
for language in ["en", "de"]:
    for fmt in [[], ["--md"], ["--json"]]:
        previous, _ = invoke(subjects[0], ["tree", "goal"], language, fmt)
        if fmt == ["--json"]:
            root_goal = json.loads(previous)[0]
            assert root_goal["ID"] == "PROOF" and root_goal["DueDate"] == cases["goals"][0]["due"], root_goal
            child, = root_goal["Children"]
            assert child["ID"] == cases["goals"][1]["id"] and child["DueDate"] == cases["goals"][1]["due"], child
            row, = child["Tickets"]
            assert (row["Slug"], row["Title"], row["Status"], row["GoalID"]) == tuple(cases["tickets"][0][key] for key in ["slug", "title", "status", "goal"]), row
        if args.after:
            current, _ = invoke(subjects[1], ["tree", "goal"], language, fmt)
            assert current == previous, (language, fmt, current, previous)
        results["checks"] += 1
for name, command in (("subtree", ["tree", "monorepo", "--scope", "work/alpha"]),
                      ("file", ["tree", "monorepo", "--scope", "work/alpha/top.rs"]),
                      ("goal", ["tree", "goal"])):
    times = {str(subject): [] for subject in subjects}
    for index in range(7):
        order = subjects if index % 2 == 0 else list(reversed(subjects))
        for subject in order:
            _, elapsed = invoke(subject, command, "en", ["--json"])
            times[str(subject)].append(elapsed)
    results[name] = {subject: {"samplesMs": samples, "medianMs": statistics.median(samples)} for subject, samples in times.items()}
output = generated / "routes" / ("scoped-trees-comparison.json" if args.after else "scoped-trees-baseline.json")
write_json(output, results)
print(json.dumps(results))
