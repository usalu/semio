"""🎯️ Check the packed rename interaction for a rebuilt Raster frontend."""
import json
from pathlib import Path
import re
import subprocess
import sys
import time

log, checkout = map(Path, sys.argv[1:3])
ticket = Path(__file__).absolute().parent.parent
deadline = time.monotonic() + 1800
while time.monotonic() < deadline:
    content = log.read_text(encoding="utf-8", errors="replace")
    distribution = re.search(r"^Local site raster: (.+)$", content, re.MULTILINE)
    parity = re.search(r"^live ([a-f0-9]{64}) recorded ([a-f0-9]{64}) differing (\d+)$", content, re.MULTILINE)
    if distribution and parity:
        if parity[1] != parity[2] or parity[3] != "0":
            raise SystemExit("Selected frontend inputs changed during the official build")
        break
    if "Bun v" in content and not distribution:
        raise SystemExit("The official build failed before publishing a distribution")
    time.sleep(5)
else:
    raise SystemExit("No completed and checked Raster site build appeared")

site = Path(distribution[1]).resolve(strict=True)
artifact = json.loads((site / ".semio-artifact.json").read_text(encoding="utf-8"))
if artifact.get("owner") != "os-dev:local-site:raster:react":
    raise SystemExit("The distribution does not belong to the official Raster site build")
run = ["repo", "capacity", "run", "--memory=1536", "--", "repo", "tools", "exec", "--light", "bun", "--"]
pack = [*run, str(ticket / "site/stage-raster-pages.ts"), str(site), str(checkout), "--proof-only"]
retained = None
with subprocess.Popen(pack, text=True, stdout=subprocess.PIPE, bufsize=1) as packed:
    assert packed.stdout is not None
    for line in packed.stdout:
        print(line, end="", flush=True)
        proof_line = re.match(r"^Runnable Raster proof retained at ([^;]+);", line)
        if proof_line:
            retained = proof_line[1]
    if packed.wait() != 0:
        raise subprocess.CalledProcessError(packed.returncode, pack)
if retained is None:
    raise SystemExit("The private Raster package was not retained")
proof = Path(retained).resolve(strict=True)
if not proof.is_relative_to((ticket / "🗑️generated").resolve()):
    raise SystemExit("Raster proof was retained outside the ticket")
browser = json.dumps(str(ticket / "site/raster-release-browser.ts"))
folder = json.dumps(str(proof))
script = f"import {{ verifyRasterScenarios }} from {browser}; await verifyRasterScenarios({folder}, /^Keyboard layer rename$/, 1, undefined, false, true);"
subprocess.run([*run, "-e", script], check=True)
