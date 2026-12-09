import json
import subprocess
import sys
from pathlib import Path

if len(sys.argv) != 2 or not Path(sys.argv[1]).is_absolute():
    raise SystemExit("pass the absolute path of the verified candidate frontend")
root = Path(__file__).parent / "🗑️generated"
result = subprocess.run([sys.argv[1], "cache", "cargo-unit-hashes-lease", f"--store={root}", "--language=en"], input='{"type":"invalid"}\n', capture_output=True, text=True, timeout=15)
try:
    events = [json.loads(line) for line in result.stdout.splitlines()]
except ValueError as error:
    raise SystemExit(f"non-protocol output: {error}")
if result.returncode != 2 or events != [{"type": "refused", "reason": "cargo.native-lease-invalid-request"}]:
    raise SystemExit(f"unexpected status/events: {result.returncode} {events}")
print("lease endpoint refused malformed input without admitting")
