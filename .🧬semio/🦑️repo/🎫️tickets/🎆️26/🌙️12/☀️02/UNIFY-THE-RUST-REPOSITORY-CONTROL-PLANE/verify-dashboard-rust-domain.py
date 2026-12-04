"""🏛️ Verify headless typed dashboard actions against an independent SQLite oracle."""

import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

binary, artifacts = map(Path, sys.argv[1:])
checkout = Path.cwd()
repo = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
catalogue = json.loads((repo / "📜️statutes/🧬️schema/🔣️statutes.json").read_bytes())
goal_template = json.loads((repo / "🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json").read_bytes())["repository"]["document"]

def check(area):
    root = area / "w"
    root.mkdir()
    (root / ".git").mkdir()
    profiles = ["nx", "bazel", "semio"]
    tools = [{"id": name, "verb": "test", "command": ["repo", "--tool=" + name, "test-file", "--dry-run", "--", "probe.rs"]} for name in profiles]
    (root / "📋️project.json").write_text(json.dumps({"name":"fixture", "targets":{}, "metadata":{"semio":{"dashboard":{"tools":tools}}}}))
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "probe.rs").write_text("pub fn target() { println!(\"statute fixture\"); }\n")
    env = dict(os.environ, SEMIO_DASHBOARD_RUNTIME_DIR=str(area / "runtime"), SEMIO_LANGUAGE="en", SEMIO_REPO_IMPLEMENTATION="go")
    with sqlite3.connect(":memory:") as oracle:
        oracle.executescript("CREATE TABLE goals(id text, fact text); CREATE TABLE statutes(kind text, policy text);")
        for goal, status, title in [("ZETA", "open", "Željko"), ("ALPHA", "open", "A validation goal")]:
            fact = json.dumps({**goal_template, "title": title, "status": status}, ensure_ascii=False)
            row = root / ".🧬semio/🦑️repo/🎯️goals" / goal / "🎯️goal.json"
            row.parent.mkdir(parents=True)
            row.write_text(fact, encoding="utf-8")
            oracle.execute("INSERT INTO goals VALUES (?, ?)", (goal, fact))
        oracle.executemany("INSERT INTO statutes VALUES (?, ?)", ((row["kind"], row["policyId"]) for row in catalogue["statutes"]))

        def run(*words):
            result = subprocess.run([binary, *words], cwd=root, env=env, stdin=subprocess.DEVNULL, capture_output=True, encoding="utf-8", timeout=25)
            assert result.returncode == 0, (words, result.returncode, result.stdout, result.stderr)
            return result.stdout.strip()

        try:
            plan = json.loads(run("run", "repo:goals.list", "--dry-run"))["processes"][0]
            assert Path(plan["cmd"]).samefile(binary), plan
            assert plan["args"][:2] == ["repo-view", "--action"] and json.loads(plan["args"][2]) == "GoalsList", plan
            expected = "\n".join(row[0] for row in oracle.execute("SELECT id||' ['||json_extract(fact,'$.status')||'] '||json_extract(fact,'$.title') FROM goals ORDER BY id"))
            for name in profiles:
                tool = json.loads(run("run", "tool:fixture/" + name, "--dry-run"))["processes"][0]
                assert tool["cmd"] == "repo" and tool["args"] == next(entry["command"][1:] for entry in tools if entry["id"] == name)
            actual = run("run", "repo:goals.list")
            assert actual == expected, (actual, expected)
            assert run("run", "repo:statutes.catalog").count("autofixable=") == len(catalogue["statutes"])
            tree = json.loads(run("command-tree", "--dump-tree"))
            def leaves(node):
                if node.get("leaf", {}).get("kind") == "repo":
                    yield node["leaf"]
                for child in node.get("children", []):
                    yield from leaves(child)
            repo_leaves = list(leaves(tree))
            assert any(row["action"] == "goals.list" for row in repo_leaves)
            assert all(set(row) == {"kind", "action"} for row in repo_leaves)
            def breaches(output):
                return [line for line in output.splitlines() if not line.startswith(("[dashboard]", "analyze "))]
            all_rows = breaches(run("run", "repo:analyze:rust"))
            wanted = {row[0] for row in oracle.execute("SELECT kind FROM statutes WHERE policy='code'")}
            code = [row for row in all_rows if row.split(" ", 1)[0] in wanted]
            assert code, all_rows
            filtered = json.loads(run("run", "repo:analyze:rust", "--param", "policy=code", "--dry-run"))["processes"][0]
            assert json.loads(filtered["args"][2]) == {"Analyze": {"scope": "rust", "policy": "code"}}
            assert breaches(run("run", "repo:analyze:rust", "--param", "policy=code")) == code
            print(json.dumps({"goals": len(expected.splitlines()), "statutes": len(catalogue["statutes"]), "repoLeaves": len(repo_leaves), "toolProfiles": len(profiles), "breaches": len(all_rows), "codeBreaches": len(code)}))
        finally:
            subprocess.run([binary, "daemon", "stop"], cwd=root, env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=6)

with tempfile.TemporaryDirectory(prefix="repo-domain-", dir=artifacts) as directory:
    check(Path(directory))
