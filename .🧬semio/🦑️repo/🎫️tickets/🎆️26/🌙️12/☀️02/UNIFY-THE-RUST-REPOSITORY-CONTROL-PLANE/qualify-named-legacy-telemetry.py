"""🛰️ Run the public human profile test on an eligible worker selected from fresh signed data."""
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
reader = generated / "cs/stream-df8a4c15012a/repo"
fixture = next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/📚*/🏗*/*profile/🧪*tests/🟦*.ts")).relative_to(Path.cwd())
options = ["--platform=darwin-arm64", "--seconds=45", "--memory=1536"]
probe = subprocess.run(["repo", "--lang=en", "tools", "exec", "--light", "bun", "--",
                        ticket / "observe-named-legacy-telemetry.ts", reader, fixture, *options],
                       text=True, capture_output=True, timeout=30)
if probe.returncode:
    sys.exit(probe.stderr[-1200:])
placement = json.loads(probe.stdout)
(routes / "named-profile-legacy-telemetry-placement.json").write_text(json.dumps(placement))
eligible = [row for row in placement["workers"] if row["eligible"]]
if not eligible:
    print("No eligible worker in the signed placement observation")
    sys.exit(2)
selected = max(eligible, key=lambda row: row["freeMegabytes"])
name = selected["origin"]
print("Dispatching to", name, flush=True)
with (routes / "named-profile-legacy-telemetry-public.log").open("w") as output:
    run = subprocess.run(["repo", "--lang=en", "fleet", "run", "--on=" + name,
                          *options, "test-file", "--", fixture], stdout=output, stderr=subprocess.STDOUT, timeout=90)
print("Public command exit", run.returncode)
sys.exit(run.returncode)
