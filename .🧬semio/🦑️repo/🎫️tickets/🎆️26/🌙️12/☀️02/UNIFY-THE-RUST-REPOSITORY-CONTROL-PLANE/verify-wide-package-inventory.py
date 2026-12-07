"""📦 Exercise early, late and missing package installations on the real CLI."""
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
case = json.loads((root / "🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/🔎️resolve/package-roots.json").read_text())["earlyMatch"]
baseline, candidate = map(Path, sys.argv[1:])
subjects = [("before",baseline), ("after",candidate)]
rows = []
with tempfile.TemporaryDirectory(dir=generated, prefix="wild-") as scratch:
    work = Path(scratch)
    (work / "🧰️framework").symlink_to(root / "🧰️framework", target_is_directory=True)
    (work / "package.json").write_text('{"workspaces":[]}')
    (work / "📋️project.json").write_text("{}")
    store = work / ".cache/b/t/m/nx"
    count = case["installations"]
    for n in reversed(range(count)):
        (store / str(n).zfill(case["nameWidth"])).mkdir(parents=True)
    with sqlite3.connect(":memory:") as db:
        ordered = [name for name, in db.execute("SELECT value FROM json_each(?) ORDER BY CAST(value AS BLOB)", (json.dumps(os.listdir(store)),))]
    env = {k:v for k,v in os.environ.items() if not k.startswith("SEMIO_") and k != "REPO_ROOT"}
    env.update(SEMIO_WORKSPACE_ROOT=str(work), REPO_ROOT=str(work), SEMIO_TOOL_NODE="/usr/bin/true", PATH="/usr/bin:/bin")
    for scenario in case["lookups"]:
        name, index = scenario["name"], scenario["installation"]
        settings = env if scenario["interpreter"] else dict(env, SEMIO_TOOL_NODE="/absent/fixture", PATH="/absent/fixture", HOME=str(work))
        paths = [store / n / "node_modules/nx/dist/bin/nx.js" for n in ordered]
        if index is not None:
            paths[index].parent.mkdir(parents=True, exist_ok=True)
            paths[index].write_text("// inventory witness\n")
        elapsed = {"before":[], "after":[]}
        for iteration in range(5):
            pair = []
            for label, actor in subjects[::1 if iteration % 2 == 0 else -1]:
                start = time.perf_counter_ns()
                data = subprocess.check_output([actor, "--repo", work, "--lang=en", "tools", "list", "--json"], cwd=work, env=settings, timeout=30)
                elapsed[label].append((time.perf_counter_ns() - start) / 1e6)
                row = next(row for row in json.loads(data) if row["id"] == "nx")
                tried = [path for path in row["tried"] if str(store) + os.sep in path]
                selected = scenario["selected"]
                expected = paths[:scenario["visited"]]
                assert tried == list(map(str, expected))
                if selected:
                    assert row["prefix"] == [str(paths[index])]
                else:
                    assert row["command"] is None
                pair.append(data)
            assert pair[0] == pair[1]
        text_samples = {"before": [], "after": []}
        for iteration in range(5):
            pair = []
            for label, actor in subjects[::1 if iteration % 2 == 0 else -1]:
                start = time.perf_counter_ns()
                text = subprocess.check_output([actor, "--repo", work, "--lang=en", "tools", "list"], cwd=work, env=settings, timeout=30)
                text_samples[label].append((time.perf_counter_ns() - start) / 1e6)
                pair.append(text)
            assert pair[0] == pair[1]
        if index is not None:
            paths[index].unlink()
        rows.append(dict(case=name, installations=count, visited=len(expected), samplesMs=elapsed, textMs=text_samples,
                         textMedianMs={key:statistics.median(value) for key,value in text_samples.items()},
                         medianMs={key:statistics.median(value) for key,value in elapsed.items()}))
digests = {name:hashlib.sha256(subject.read_bytes()).hexdigest() for name,subject in subjects}
(generated / "routes" / ("wide-package-inventory-" + digests["after"][:12] + ".json")).write_text(json.dumps(dict(subjects=digests, cases=rows),indent=2))
print([(row["case"], row["visited"], row["medianMs"]) for row in rows])
