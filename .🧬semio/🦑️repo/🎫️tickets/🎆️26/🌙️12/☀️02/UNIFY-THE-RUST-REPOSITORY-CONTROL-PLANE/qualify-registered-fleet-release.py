"""🔭 Qualify the exact checkout selected by the registered macOS release build."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
repo = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
routes = ticket/"🗑️generated/routes"
run_log, expected = map(Path, sys.argv[1:3])
features = sys.argv[3:] or ["--fleet-stream"]
if any(feature not in ("--fleet-stream","--checkpoint") for feature in features): raise ValueError("Unknown release check")
with run_log.open() as stream:
    owner_log = os.environ.get("SEMIO_QUALIFICATION_OWNER_LOG")
    if owner_log:
        owner = Path(owner_log).resolve(strict=True)
        if owner != run_log.with_name(run_log.stem+"-admission.log").resolve(strict=True):
            raise ValueError("Admission record must be paired with the registered build")
        with owner.open() as admission:
            first = admission.readline()
    else:
        first = stream.readline()
    run = re.match(r"Run ([0-9TZ]+)-(\d+)-([a-z0-9]+):",first)
    if not run: raise ValueError("Registered run identity missing")
    pid = int(run.group(2))
    while True:
        line = stream.readline()
        short = re.match(r"Snapshot ([0-9a-f]{12}) (?:captured|reused)",line)
        if short:
            cut = repo/".cache/s"/short.group(1)
            break
        if line.startswith('{"reason":"compiler-artifact"'):
            manifest = Path(json.loads(line)["manifest_path"])
            cut = next((p for p in manifest.parents if p.parent == repo/".cache/s"),None)
            if cut is not None: break
        if not line:
            os.kill(pid,0)
            time.sleep(2)

report = routes/("fleet-release-"+cut.name+"-materials.json")
subprocess.run([sys.executable,ticket/"verify-sealed-release-materials.py",repo,cut,expected,report],check=True)
receipt = json.loads((cut/".snapshot.json").read_bytes())
print(f"Verified {cut}: {len(json.loads(expected.read_bytes()))} selected materials",flush=True)
label = "fleet-release-"+cut.name+"-macos-qualification.log"
binary = next(repo.glob(".🧬semio/*repo/*cache/*bin")) / "release/repo/repo"
with (routes/label).open("wb") as log:
    subprocess.run([sys.executable,ticket/"await-release-qualification.py",str(pid),shutil.which("repo"),binary,cut],stdout=log,stderr=subprocess.STDOUT,check=True)
with (routes/("fleet-release-"+cut.name+"-macos-extra.log")).open("wb") as log:
    subprocess.run([sys.executable,ticket/"qualify-stage-placement-release.py",label,receipt["digest"],str(os.getpid()),*features],stdout=log,stderr=subprocess.STDOUT,check=True)
print("macOS planner, public interfaces, Stage, placement and streamed output passed",flush=True)
