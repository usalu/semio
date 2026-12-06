"""🌍️ Pair live public worker reports while preserving real Store mutations."""
import json
import os
import re
import statistics
import subprocess
import sys
import time

before, after, requested = sys.argv[1:]
phases = {
    name: re.compile(rf"\t{re.escape(name)}\t[\d.]+\t([\d.]+)\t")
    for name in ("tool.fleet.workers.trees.plan.heads", "tool.fleet.workers.trees", "tool.fleet")
}
marker = "tool.fleet.workers.trees.heads.native"
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_FLEET_NATIVE_")}
env["SEMIO_REPO_PROFILE"] = "1"
samples = []
for pair in range(int(requested)):
    language = ("en", "de")[pair % 2]
    trees = {}
    variants = [("retained", before), ("native", after)]
    for mode, executable in (variants if pair % 2 == 0 else variants[::-1]):
        start = time.monotonic()
        command = [executable, f"--lang={language}", "fleet", "status", "--section=workers", "--json"]
        child = subprocess.run(command, env=env, capture_output=True, text=True, timeout=14)
        elapsed = (time.monotonic() - start) * 1000
        report = json.loads(child.stdout) if child.stdout.strip() else {}
        workers = (report.get("workers") or report.get("sections", {}).get("workers", {})).get("rows", [])
        trees[mode] = {row["origin"]: row["tree"] for row in workers if row.get("tree") is not None}
        result = {key: float(match[1]) for key, pattern in phases.items() if (match := pattern.search(child.stderr)) is not None}
        sample = {"pair": pair, "language": language, "mode": mode, "status": child.returncode,
                  "wallMs": elapsed, "rows": len(workers), "trees": len(trees[mode]),
                  "native": marker in child.stderr, "phaseMs": result}
        samples.append(sample)
        print(json.dumps(sample), flush=True)
    retained, native = trees["retained"], trees["native"]
    common = set(retained) & set(native)
    fields = sorted({key for origin in common for key in retained[origin] if retained[origin].get(key) != native[origin].get(key)})
    print(json.dumps({"pair": pair, "exactTrees": sum(retained[origin] == native[origin] for origin in common),
                      "commonTrees": len(common), "unionTrees": len(set(retained) | set(native)), "changedFields": fields}), flush=True)
for mode in ("retained", "native"):
    selected = [row for row in samples if row["mode"] == mode and row["status"] == 0]
    if selected:
        print(json.dumps({"mode": mode, "wallMedianMs": statistics.median(row["wallMs"] for row in selected),
                          "phaseMedianMs": {phase: statistics.median(times) for phase in phases if
                                             (times := [row["phaseMs"][phase] for row in selected if phase in row["phaseMs"]])}}))
