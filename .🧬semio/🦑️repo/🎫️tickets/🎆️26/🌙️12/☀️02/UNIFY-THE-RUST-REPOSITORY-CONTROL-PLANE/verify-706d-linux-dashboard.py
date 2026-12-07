"""🐧 Run the exact hold-and-replay keyboard contract under an ARM64 Linux kernel."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
guest = generated / "linux-guest"
cut = "706d83b4acab"
source = Path.cwd() / ".cache/s" / cut
linux_target = "aarch64-unknown-linux-musl"
journey = "a_cancelled_task_replays_its_exact_terminal_receipt_after_reattaching"
fallback = sys.argv[1:] == ["--retained-debug"]
assert not sys.argv[1:] or fallback


def digest(path):
    """🔏️ Witness the exact source, terminal and guest material."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


driver_spec = routes / "706d-dashboard-linux-driver.json"
driver = json.loads(driver_spec.read_bytes())
source_digest = driver["sourceDigest"]
assert source_digest.startswith(cut) and driver["target"] == linux_target
dashboard_spec = routes / (cut + "-dashboard-linux-subject.json")
if fallback:
    dashboard = {"binary": str(guest / "build" / linux_target / "debug/semio"),
                 "sha256": "5b74f8e4b593fbcf14b7897780fd994678d9297b92e2d04c84eb2258a3e5a6f4",
                 "cut": None, "profile": "retained-debug"}
else:
    dashboard = json.loads(dashboard_spec.read_bytes())
    assert Path(dashboard["root"]) == source and dashboard["cut"] == source_digest
    assert dashboard["target"] == linux_target
    dashboard["profile"] = "release"
probe = guest / "probe-dashboard-measured"
runner = ticket / "run-linux-guest.py"
inputs = {source / ".snapshot.rows": source_digest,
          Path(driver["driver"]): driver["sha256"], Path(dashboard["binary"]): dashboard["sha256"],
          **{source / path: sha for path, sha in driver["materials"].items()},
          **{p: digest(p) for p in (probe, runner, Path(__file__), driver_spec, Path(driver["log"]),
                                   *(guest / name for name in ("Image", "initramfs", "vfkit", "bun-linux.zip")))}}
if not fallback:
    inputs[dashboard_spec] = digest(dashboard_spec)
assert all(digest(path) == expected for path, expected in inputs.items())
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_GUEST_")}
env.update(SEMIO_GUEST_DASHBOARD_HUMAN="1", SEMIO_GUEST_DASHBOARD_MEMORY="512",
           SEMIO_GUEST_DASHBOARD_PROBE=str(probe), SEMIO_GUEST_DASHBOARD_JOURNEY=journey,
           SEMIO_GUEST_DASHBOARD_BINARY=dashboard["binary"], SEMIO_GUEST_DASHBOARD_BINARY_SHA=dashboard["sha256"],
           SEMIO_GUEST_DASHBOARD_TEST_LOG=driver["log"], SEMIO_GUEST_DASHBOARD_DRIVER_SHA=driver["sha256"],
           SEMIO_GUEST_DASHBOARD_SOURCE=str(source), SEMIO_GUEST_DASHBOARD_SOURCE_SHA=source_digest)
scope = "retained-debug" if fallback else "sealed-release"
log = routes / ("706d-dashboard-linux-" + scope + ".log")
with log.open("wb") as stream:
    result = subprocess.run([sys.executable, runner], env=env, stdout=stream, stderr=subprocess.STDOUT)
output = log.read_text()
print(output, flush=True)
result.check_returncode()
serial_path = Path(re.search(r"^guest serial (.+)$", output, re.MULTILINE)[1])
assert serial_path.parent.parent == guest and serial_path.name == "serial.log"
serial = serial_path.read_text()
assert "1 passed; 0 failed" in serial and "SEMIO_LINUX_DASHBOARD_HUMAN_PASS" in serial
samples = re.findall(r"^(en|de) selected task cancellation receipt (.+)$", serial, re.MULTILINE)
assert [locale for locale, _ in samples] == ["en", "de"]
assert all(digest(path) == expected for path, expected in inputs.items())
record = {"kernel": "Linux", "target": linux_target, "scope": scope, "dashboard": dashboard,
          "fixtureSource": source_digest, "driver": driver, "journey": journey, "samples": dict(samples),
          "serial": str(serial_path), "serialSha256": digest(serial_path),
          "inputs": {str(path): expected for path, expected in inputs.items()}}
(routes / ("706d-dashboard-linux-" + scope + ".json")).write_text(json.dumps(record, ensure_ascii=False))
