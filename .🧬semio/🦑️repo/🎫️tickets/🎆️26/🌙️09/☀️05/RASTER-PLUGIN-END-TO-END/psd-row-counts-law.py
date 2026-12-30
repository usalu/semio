"""🧪️ Runs neutral PSD/PSB table laws against the standalone Rust cursor harness."""
import json
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
law = json.loads((ticket / "psd-row-counts.json").read_text())
binary = ticket / "🗑️generated/psd-row-counts-harness"
checks = 0
for case in law["cases"]:
    for budget in law["budgets"]:
        args = [case["fileVersion"], case["rows"], case["rowBytes"], case["available"], budget]
        result = subprocess.run([str(binary), *map(str, args), bytes(case["table"]).hex()], text=True, capture_output=True, check=True)
        outcome, total, work = result.stdout.strip().split(",")
        assert outcome == case["expect"], (case["id"], budget, outcome)
        assert int(work) <= max(1, budget), (case["id"], budget, work)
        if outcome == "ok":
            assert int(total) == case["total"], (case["id"], budget, total)
        checks += 1
print(f"{checks} bounded PSD/PSB row-table runs passed")
