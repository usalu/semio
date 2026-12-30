"""📡 Read a managed Architect descriptor or Pages run without printing Cargo JSON."""
import argparse
import json
import re
import time
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("receipt", nargs="+")
parser.add_argument("--wait", type=float, default=0)
args = parser.parse_args()
if not 0 <= args.wait <= 60:
    parser.error("--wait must be between zero and sixty seconds")
runs = Path(".cache/f/runs")
valid = re.compile(r"\d{8}T\d{9}Z-\d+-[a-z0-9]+")
if any(valid.fullmatch(run) is None for run in args.receipt):
    parser.error("Provide exact repository run receipt IDs.")

def load(run):
    path = runs / run
    return json.loads((path / "run.json").read_text()), path / "output.log"

deadline = time.monotonic() + args.wait
while time.monotonic() < deadline and all(load(run)[0]["state"] == "running" for run in args.receipt):
    time.sleep(min(2, max(0, deadline - time.monotonic())))

for run in args.receipt:
    record, log = load(run)
    artifacts = []
    errors = []
    milestones = []
    latest = None
    with log.open(errors="replace") as stream:
        for line in stream:
            line = line.rstrip()
            if line.startswith(('{"reason":"compiler-artifact"', '{"reason":"compiler-message"')):
                try:
                    row = json.loads(line)
                    if row["reason"] == "compiler-artifact":
                        artifacts.append(row["target"]["name"])
                    elif row["message"].get("level") == "error":
                        errors.append(row["message"]["message"])
                except (KeyError, json.JSONDecodeError):
                    continue
            elif line.startswith(("error:", "error[", "First failure")):
                errors.append(line[:380])
            elif line.startswith(("[snapshot]", "Browser support:", "Play standalone verified cohort",
                                  "Architect descriptor verified", "Architect catalog admitted",
                                  "Architect proof checkout", "Architect production checkout")):
                milestones.append(line[:460])
            elif line.startswith(("[artifact-rust:", "   Compiling ", "   Finished ",
                                  "[repo] still working", "Reading the project graph slice")):
                latest = line[:380]
    print(run, record["state"], record.get("exitCode"))
    if artifacts:
        print("compiler artifacts", len(artifacts), "| latest", ", ".join(artifacts[-4:]))
    for milestone in milestones[-4:]:
        print(milestone)
    if latest:
        print(latest)
    for error in dict.fromkeys(errors[-8:]):
        print(error)
