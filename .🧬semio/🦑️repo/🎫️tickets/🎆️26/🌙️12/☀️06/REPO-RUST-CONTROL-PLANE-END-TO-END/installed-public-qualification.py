"""Exercise the currently installed signed Repo pair without changing its activation."""
from hashlib import file_digest
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

path = Path(__file__).with_name("held-public-qualification.py")
spec = importlib.util.spec_from_file_location("public_qualification", path)
suite = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(suite)
launcher = Path(sys.argv[1])
if not launcher.is_absolute():
    sys.exit("Qualification requires an absolute launcher path")
stable = launcher.resolve(strict=True)
store = Path.home() / ".local/share/semio/repo"
generation = sys.argv[2]
current = store / "current.json"
dispatch = store / "dispatch-native.json"
frontend = store / "g" / generation / ("repo.exe" if os.name == "nt" else "repo")

startup_probes = [argument.partition("=")[2] for argument in sys.argv[3:] if argument.startswith("--startup-probe=")]
startup_budgets = [argument.partition("=")[2] for argument in sys.argv[3:] if argument.startswith("--startup-p95-us=")]
if startup_probes or startup_budgets:
    if len(startup_probes) != 1 or len(startup_budgets) != 1 or not Path(startup_probes[0]).is_absolute():
        sys.exit("Specify an absolute --startup-probe and one positive --startup-p95-us budget")
    startup_budget = int(startup_budgets[0])
    if startup_budget < 1:
        sys.exit("Startup p95 budget must be positive")
watched = (current, dispatch, stable, frontend)

def identity(path):
    facts = path.stat()
    with path.open("rb") as stream:
        return facts.st_dev, facts.st_ino, facts.st_mtime_ns, file_digest(stream, "sha256").hexdigest()

def startup_meets_budget(report, budget):
    try:
        if report["version"] != 1 or report["mode"] != "installed-repeated-spawn":
            return False
        commands = report["commands"]
        if set(commands) != {"help", "version"}:
            return False
        for row in commands.values():
            if row["warmup"] != "ok" or len(row["samples"]) != 20:
                return False
            if any(sample["outcome"] != "ok" or type(sample["elapsedUs"]) is not int or sample["elapsedUs"] < 0
                   for sample in row["samples"]):
                return False
            timings = sorted(sample["elapsedUs"] for sample in row["samples"])
            if row["distribution"] != {"p50Us": timings[9], "p95Us": timings[18]} or timings[18] > budget:
                return False
        return True
    except (AttributeError, KeyError, TypeError):
        return False


before = {path: identity(path) for path in watched}
binding = json.loads(dispatch.read_bytes())
if (json.loads(current.read_bytes())["generation"] != generation
        or binding["generation"] != generation or binding["digest"] != before[stable][-1]):
    sys.exit("Launcher and generation must match the installed dispatch record")
print(json.dumps({"generation": generation, "frontend": before[frontend][-1], "dispatcher": before[stable][-1]}), flush=True)
with ThreadPoolExecutor(max_workers=2) as executor:
    jobs = {name: executor.submit(suite.run, stable, name) for name in suite.SUITES}
    failed = False
    for name, operation in jobs.items():
        status, diagnostic, output = operation.result()
        print(json.dumps({"suite": name, "status": status}), flush=True)
        if status:
            failed = True
            print(diagnostic[-2500:] or output[-1500:], flush=True)
if "--real-public" in sys.argv[3:]:
    status, diagnostic, output = suite.run(stable, "installed-real-public-smoke.py")
    print(json.dumps({"suite": "installed-real-public-smoke.py", "status": status}), flush=True)
    print(output.rstrip() if status == 0 else diagnostic[-2500:] or output[-1500:], flush=True)
    failed |= status != 0
if startup_probes:
    report = None
    try:
        startup = subprocess.run([startup_probes[0], stable, "20", "2000"], capture_output=True, timeout=90, check=False)
        if startup.returncode == 0:
            report = json.loads(startup.stdout)
    except (OSError, ValueError, subprocess.TimeoutExpired):
        pass
    valid = startup_meets_budget(report, startup_budget)
    print(json.dumps({"suite": "installed-startup", "status": int(not valid),
                      "p95BudgetUs": startup_budget, "observations": report}), flush=True)
    failed |= not valid
assert {path: identity(path) for path in watched} == before, "Installed provenance changed during qualification"
sys.exit(int(failed))
