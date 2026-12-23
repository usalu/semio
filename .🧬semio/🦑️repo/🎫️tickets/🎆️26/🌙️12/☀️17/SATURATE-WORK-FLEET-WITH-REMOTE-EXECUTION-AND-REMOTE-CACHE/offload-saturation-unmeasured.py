"""Watches the host capacity ledger of this machine (read only) for grants older than 20 s without a measured footprint, and records whether their holder still beats (age of the grant file), what it runs and how busy it is.

Usage: python3 offload-saturation-unmeasured.py <out.jsonl> <seconds>
"""

import glob
import json
import os
import subprocess
import sys
import time

out, seconds = sys.argv[1], int(sys.argv[2])
ledger = os.path.expanduser("~/Library/Caches/semio/host-capacity/grants")
end = time.time() + seconds
while time.time() < end:
    for path in glob.glob(f"{ledger}/*"):
        try:
            with open(path, encoding="utf-8") as file:
                grant = json.load(file)
            beat = time.time() - os.path.getmtime(path)
        except (OSError, ValueError):
            continue
        if not isinstance(grant, dict) or "observedMegabytes" not in grant or "admittedAtMs" not in grant:
            continue
        age = time.time() - grant["admittedAtMs"] / 1000
        if grant["observedMegabytes"] is not None or age < 2:
            continue
        ps = subprocess.run(["ps", "-o", "state=,%cpu=,command=", "-p", str(grant["pid"])], capture_output=True, text=True).stdout.strip()
        with open(out, "a", encoding="utf-8") as file:
            file.write(json.dumps({"at": round(time.time()), "id": grant["id"], "operation": grant["operation"], "label": grant.get("label"), "megabytes": grant["reservedMegabytes"], "age": round(age), "secondsSinceBeat": round(beat), "pid": grant["pid"], "retained": grant.get("retainReservation"), "process": ps[:400]}, ensure_ascii=False) + "\n")
    time.sleep(1)
