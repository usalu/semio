import os
from pathlib import Path
import re
import subprocess
import sys
import time

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source_digest, product_log, name = sys.argv[1:]
if not re.fullmatch(r"[a-f0-9]{64}", source_digest) or not re.fullmatch(r"[a-z0-9-]+", name):
    raise SystemExit("Expected a complete source digest and a fresh acceptance name")
log = generated / Path(product_log).name
report = generated / "claude" / f"acceptance-{name}" / "report.json"
if report.exists():
    raise SystemExit("The acceptance report already exists")
port_pattern = re.compile(r"\[dev\] serving layout for agent [^\r\n]+? at http://127\.0\.0\.1:(\d{1,5})(?:\W|$)")
capture = f"digest {source_digest}"
deadline = time.monotonic() + 4 * 60 * 60
offset = 0
partial = ""
seen_capture = False
print(f"Watching source {source_digest} for the local Layout listener", flush=True)
while time.monotonic() < deadline:
    if log.exists():
        with log.open(encoding="utf-8", errors="replace") as stream:
            stream.seek(offset)
            output = partial + stream.read()
            offset = stream.tell()
        lines = output.splitlines(keepends=True)
        partial = lines.pop() if lines and not lines[-1].endswith("\n") else ""
        for line in lines:
            if "[snapshot] source root " in line and capture in line:
                seen_capture = True
            if line.startswith("OwnedCommandFailure:") or "Cancelled (SIG" in line:
                raise SystemExit(line.rstrip())
            match = port_pattern.search(line)
            if seen_capture and match and 1 <= int(match.group(1)) <= 65535:
                break
        else:
            time.sleep(3)
            continue
        break
    time.sleep(3)
else:
    raise SystemExit("Timed out waiting for the current Layout listener")

port = int(match.group(1))
environment = dict(os.environ, SEMIO_PROBE_URL=f"http://127.0.0.1:{port}/?plugin=layout", SEMIO_PROBE_RUN=name, SEMIO_PROBE_STEPS="")
print(f"Running A1–A11 on the current Layout listener at port {port}", flush=True)
journey = subprocess.run(
    ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "claude-layout-acceptance.mjs")],
    env=environment,
)
if not report.is_file():
    raise SystemExit(journey.returncode or 1)
verification = subprocess.run(
    ["repo", "tools", "exec", "--light", "node", "--", str(ticket / "prototype-layout-evidence-verify.mjs"), str(report)],
    env=environment,
)
raise SystemExit(journey.returncode or verification.returncode)
