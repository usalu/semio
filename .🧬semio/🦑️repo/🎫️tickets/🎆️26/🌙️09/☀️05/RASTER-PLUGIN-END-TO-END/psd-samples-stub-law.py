"""🧪️ Pass the neutral allocation vector to the standalone value-stub harness."""
import json
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
law = json.loads((ticket / "psd-allocation-law.json").read_text())
steps = law["steps"]
assert law["capacity"] == 8
assert [step["state"] for step in steps] == ["unreserved", "failed", "failed", "retired"]
args = [steps[0]["grant"], steps[1]["grant"], steps[1]["allocatorCapacity"], steps[2]["grant"]]
result = subprocess.run([str(ticket / "🗑️generated/psd-samples-stub"), *map(str, args)], text=True, capture_output=True, check=True)
print(result.stdout.strip())
