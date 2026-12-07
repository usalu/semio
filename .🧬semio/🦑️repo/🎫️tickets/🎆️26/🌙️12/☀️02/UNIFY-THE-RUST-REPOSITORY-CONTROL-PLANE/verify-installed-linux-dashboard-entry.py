"""🐧 Observe the installed-source Repo's CLI and MCP through the optimized Linux dashboard."""
import argparse
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
sys.dont_write_bytecode = True
from qualification_source import hold_qualification_source

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
guest = generated / "linux-guest"
installed = Path(shutil.which("repo")).resolve().with_name("release-source.json")
active = json.loads(installed.read_bytes())
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--audit-only", action="store_true")
parser.add_argument("--runtime-source")
parser.add_argument("--repo-receipt", type=Path)
options = parser.parse_args()
assert bool(options.runtime_source) == bool(options.repo_receipt)
repo_receipt = options.repo_receipt.resolve() if options.repo_receipt else routes / (active["source"][:12] + "-linux-subject.json")
assert repo_receipt.parent == routes
repo = json.loads(repo_receipt.read_bytes())
if options.repo_receipt is None:
    assert repo["cut"] == active["source"] and repo["source"]["lock"] == active["lock"]
else:
    assert re.fullmatch(r"[a-f0-9]{64}", repo["cut"]) and repo["source"]["sourceDigest"] == repo["cut"]
dashboard_receipt = routes / "706d83b4acab-dashboard-linux-subject.json"
dashboard = json.loads(dashboard_receipt.read_bytes())
runtime_cut = options.runtime_source or dashboard["cut"]
assert re.fullmatch(r"[a-f0-9]{64}", runtime_cut)
source = Path.cwd() / ".cache/s" / runtime_cut[:12]
hold_qualification_source(Path.cwd(), runtime_cut)
driver_receipt = routes / "706d-dashboard-linux-driver.json"
driver = json.loads(driver_receipt.read_bytes())
assert repo["target"] == dashboard["target"] == driver["target"] == "aarch64-unknown-linux-musl"
assert driver["sourceDigest"] == dashboard["cut"]
runner = ticket / "run-linux-guest.py"
probe = guest / "probe-dashboard-test-file"
output_prefix = "706d-dashboard-entry-linux" if options.runtime_source is None else runtime_cut[:12] + "-dashboard-entry-linux"
objdump = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin/llvm-objdump"


def digest(path):
    """🔏️ Witness the pinned Linux Repo, dashboard and independent PTY driver."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


known = {Path(repo["binary"]): repo["sha256"], Path(dashboard["binary"]): dashboard["sha256"],
         Path(driver["driver"]): driver["sha256"], source / ".snapshot.rows": runtime_cut,
         **{source / path: sha for path, sha in driver["materials"].items()},
         **{p: digest(p) for p in (installed, repo_receipt, dashboard_receipt, driver_receipt,
                                  Path(driver["log"]), runner, probe, objdump, Path(__file__),
                                  *(guest / name for name in ("Image", "initramfs", "vfkit", "bun-linux.zip")))}}
assert all(digest(path) == expected for path, expected in known.items())
symbols = {}
for name, subject, callee in (("installedSourceRepo", repo, "12run_selected"), ("sealedStandalone", dashboard, "3run")):
    binary = Path(subject["binary"])
    records = subprocess.check_output([objdump, "--syms", binary], text=True, timeout=30).splitlines()
    main, = (line.split()[-1] for line in records if line.endswith(("_4repo4main", "_5semio4main")))
    target, = (line.split()[-1] for line in records if line.endswith("_30semio_framework_repo_dashboard12run_selected"))
    instructions = subprocess.check_output([objdump, "--disassemble-symbols=" + main, binary],
                                           text=True, timeout=30).splitlines()
    call = next(line.strip() for line in instructions if "\tbl\t" in line
                and line.endswith(f"_30semio_framework_repo_dashboard{callee}>"))
    symbols[name] = {"main": main, "dashboardEntry": target, "branch": call}
assert all(digest(path) == expected for path, expected in known.items())
audit = {"repo": repo, "dashboard": dashboard, "fixtureSource": runtime_cut, "symbols": symbols,
         "inputs": {str(path): expected for path, expected in known.items()}}
if options.audit_only:
    (routes / (output_prefix + "-branches.json")).write_text(json.dumps(audit, ensure_ascii=False, indent=2))
    print(json.dumps(symbols, ensure_ascii=False))
    raise SystemExit(0)
env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_GUEST_")}
env.update(SEMIO_GUEST_DASHBOARD_HUMAN="1", SEMIO_GUEST_DASHBOARD_MEMORY="768",
           SEMIO_GUEST_DASHBOARD_PROBE=str(probe), SEMIO_GUEST_DASHBOARD_REPO=repo["binary"],
           SEMIO_GUEST_DASHBOARD_BINARY=dashboard["binary"], SEMIO_GUEST_DASHBOARD_BINARY_SHA=dashboard["sha256"],
           SEMIO_GUEST_DASHBOARD_TEST_LOG=driver["log"], SEMIO_GUEST_DASHBOARD_DRIVER_SHA=driver["sha256"],
           SEMIO_GUEST_DASHBOARD_SOURCE=str(source), SEMIO_GUEST_DASHBOARD_SOURCE_SHA=runtime_cut)
cases = ("a_person_can_preview_a_file_through_the_actual_native_repo_gate",
         "an_agent_test_is_visible_read_only_after_dashboard_reattachment")
attempts = {}
for index, case in enumerate(cases):
    assert digest(Path(repo["binary"])) == repo["sha256"]
    env["SEMIO_GUEST_DASHBOARD_JOURNEY"] = case
    log = routes / f"{output_prefix}-{index}.log"
    with log.open("wb") as stream:
        result = subprocess.run([sys.executable, runner], env=env, stdout=stream, stderr=subprocess.STDOUT)
    output = log.read_text()
    print(output, flush=True)
    match = re.search(r"^guest serial (.+)$", output, re.MULTILINE)
    serial = Path(match[1]) if match else None
    attempt = {"exit": result.returncode, "log": str(log)}
    if serial:
        assert serial.parent.parent == guest
        text = serial.read_text()
        locales = re.findall(r"^(en|de) (?:native Test File preview|agent test request).+$", text, re.MULTILINE)
        attempt.update(serial=str(serial), serialSha256=digest(serial), locales=locales)
        if result.returncode == 0:
            assert repo["sha256"] in output and "SEMIO_LINUX_DASHBOARD_HUMAN_PASS" in text
            assert set(locales) == {"en", "de"} and "1 passed; 0 failed" in text
    attempts[case] = attempt
assert all(digest(path) == expected for path, expected in known.items())
record = {**audit, "driver": driver, "attempts": attempts}
(routes / (output_prefix + "-result.json")).write_text(json.dumps(record, ensure_ascii=False, indent=2))
assert all(row["exit"] == 0 for row in attempts.values())
