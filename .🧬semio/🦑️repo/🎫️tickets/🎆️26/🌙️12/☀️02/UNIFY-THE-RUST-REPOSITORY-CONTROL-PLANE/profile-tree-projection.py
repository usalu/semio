"""📈 Compare production inventory/projection phases against the same physical fixture."""
from pathlib import Path
import hashlib
import json
import statistics
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
root = generated / "tr-siblings"
assert (root / "work/sibling-179/59.rs").is_file()
candidate_paths = [Path(arg).resolve() for arg in sys.argv[1:]]
results = {}
for mode in ["inventory", "projection"]:
    samples = {str(binary): [] for binary in candidate_paths}
    for index in range(7):
        order = candidate_paths if index % 2 == 0 else list(reversed(candidate_paths))
        for binary in order:
            process = subprocess.run([binary, root, "work", mode], capture_output=True, timeout=30, check=True)
            discovery, traversal, folders, files = process.stderr.decode().strip().split("\t")
            samples[str(binary)].append({"technologyMs": float(discovery), "treeMs": float(traversal),
                                         "folders": int(folders), "files": int(files), "digest": hashlib.sha256(process.stdout).hexdigest()})
    assert len({(row["folders"], row["files"], row["digest"]) for values in samples.values() for row in values}) == 1
    results[mode] = {binary: {"samples": values, "medianMs": statistics.median(row["treeMs"] for row in values)}
                     for binary, values in samples.items()}
output = generated / "routes" / ("dense-tree-phase-baseline.json" if len(candidate_paths) == 1 else "dense-tree-phase-comparison.json")
output.write_text(json.dumps(results, ensure_ascii=False, indent=2) + "\n")
print({mode: {Path(binary).name: item["medianMs"] for binary, item in values.items()} for mode, values in results.items()})
