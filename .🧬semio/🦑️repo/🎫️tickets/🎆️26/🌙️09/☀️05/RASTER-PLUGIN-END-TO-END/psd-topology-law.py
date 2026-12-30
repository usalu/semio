"""🧪️ Runs neutral PSD section vectors against the standalone Rust topology harness."""
import json
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
law = json.loads((ticket / "psd-topology.json").read_text())
binary = ticket / "🗑️generated/psd-topology-harness"
checks = 0
for case in law["cases"]:
    records = [f"{r['section']}|{r['name']}|{int(r.get('hasGroup', False))}" for r in case["records"]]
    for budget in law["budgets"]:
        args = [budget, case.get("maximumDepth", 32), case.get("cancelAfter", -1), case.get("maximumLayers", 8192)]
        result = subprocess.run([str(binary), *map(str, args), *records], text=True, capture_output=True, check=True)
        outcome, events = result.stdout.rstrip("\n").split("\t")
        assert outcome == case["outcome"], (case["id"], budget, outcome)
        assert (events.split(",") if events else []) == case["events"], (case["id"], budget, events)
        checks += 1
print(f"{checks} bounded PSD section-topology runs passed")
