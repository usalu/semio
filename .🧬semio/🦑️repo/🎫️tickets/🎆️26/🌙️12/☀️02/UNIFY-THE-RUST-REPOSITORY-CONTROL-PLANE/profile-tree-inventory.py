"""🔬 Measure a public dense subtree with and without matching output."""
from pathlib import Path
import hashlib
import json
import os
import statistics
import subprocess
import sys
import time

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
root = generated / "tr-siblings"
assert (root / "work/sibling-179/59.rs").is_file()
args = [Path(arg).resolve() for arg in sys.argv[1:]]
assert 1 <= len(args) <= 2
env = {**os.environ, "GIT_CEILING_DIRECTORIES": str(root.parent), "SEMIO_REPO_PROFILE": "1"}
results = {}
for query in [[], ["__tree-inventory-no-match-85ccec__"]]:
    samples = {str(binary): [] for binary in args}
    for index in range(5):
        order = args if index % 2 == 0 else list(reversed(args))
        for binary in order:
            command = [binary, "--repo", root, "--lang=en", "--json", "tree", "monorepo", *query, "--scope", "work"]
            start = time.monotonic_ns()
            run = subprocess.run(command, cwd=root, env=env, capture_output=True, timeout=100)
            elapsed = (time.monotonic_ns() - start) / 1e6
            assert run.returncode == 0, (run.returncode, run.stderr[-2500:])
            samples[str(binary)].append({"wallMs": elapsed, "outputBytes": len(run.stdout), "sha256": hashlib.sha256(run.stdout).hexdigest(),
                                         "profile": run.stderr.decode(errors="replace").splitlines()})
    assert len({row["sha256"] for rows in samples.values() for row in rows}) == 1
    results["nonmatch" if query else "dense"] = {binary: {"samples": rows, "medianMs": statistics.median(row["wallMs"] for row in rows)}
                                                for binary, rows in samples.items()}
out = generated / "routes" / ("dense-tree-baseline.json" if len(args) == 1 else "dense-tree-comparison.json")
out.write_text(json.dumps(results, ensure_ascii=False, indent=2) + "\n")
print({case: {Path(binary).parent.name: row["medianMs"] for binary, row in values.items()} for case, values in results.items()})
