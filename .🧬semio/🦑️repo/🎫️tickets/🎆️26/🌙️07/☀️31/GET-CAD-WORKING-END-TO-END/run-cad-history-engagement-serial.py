"""🎛️ Re-run confirmed CAD History and Engagement warden failures in sequence."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import time

from watch_priority_owners import alive, positive_pid

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUTPUT = TICKET / "🗑️generated"
PREDECESSORS = {
    "history": "after-pane-and-import-capacity",
    "engagement": "after-engagement-warden",
}
SUITES = {"history": "⏪️history-convergence", "engagement": "🪢️commands-engagement"}


def previous_suite(lane, predecessor):
    """🪪️ Bind each retry to its actual terminal and source file."""
    base = OUTPUT / f"cad-{lane}-test-file-{predecessor}"
    row = json.loads(base.with_suffix(".json").read_text())
    lines = base.with_suffix(".stderr.log").read_text().splitlines()
    files = row.get("files", [])
    if (row.get("version") != 1 or row.get("status") != "failed" or len(files) != 1
            or files[0].get("status") != "failed"
            or not files[0].get("file", "").endswith(f"/{SUITES[lane]}/🦀️.rs")
            or not any("was ended with SIGKILL" in line and "host memory warden" in line for line in lines)
            or not any(line.startswith("Result is bound to source snapshot sha256:") for line in lines)):
        raise ValueError(f"{lane} predecessor lacks the expected warden terminal")
    return files[0]["file"]


def main():
    """🚦️ Give the two exact local tests separate compiler lifetimes."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--after-pid", type=positive_pid, action="append", required=True)
    parser.add_argument("--label", required=True)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", args.label) or len(args.label) > 40:
        parser.error("Provide a bounded lowercase attempt label")
    suites = {lane: previous_suite(lane, predecessor) for lane, predecessor in PREDECESSORS.items()}
    codes = []
    with (OUTPUT / f"cad-native-{args.label}.log").open("x", encoding="utf-8", buffering=1) as log:
        print(f"Waiting for existing native owners {args.after_pid}.", file=log)
        while any(alive(pid) for pid in args.after_pid):
            time.sleep(20)
        for lane, suite in suites.items():
            base = OUTPUT / f"cad-{lane}-test-file-{args.label}"
            print(f"Starting managed {lane} suite.", file=log)
            with (base.with_suffix(".json").open("x", encoding="utf-8") as receipt,
                  base.with_suffix(".stderr.log").open("x", encoding="utf-8") as progress):
                run = subprocess.run(["repo", "test-file", "--lang=en", "--json", "--", suite],
                                     cwd=ROOT, stdout=receipt, stderr=progress)
            codes.append(run.returncode)
            print(f"Managed {lane} exit {run.returncode}.", file=log)
    return 0 if all(code == 0 for code in codes) else 2


if __name__ == "__main__":
    raise SystemExit(main())
