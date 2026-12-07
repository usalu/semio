"""⏳ Start the registered release comparisons when the same sealed publication is frozen."""
import json
import subprocess
import sys
import time
from pathlib import Path
from release_subject import identify

ticket=Path(__file__).resolve().parent
routes=ticket/"🗑️generated/routes"
capture, build, baseline, previous, volume, bun, dependencies=map(Path,sys.argv[1:8])
source=json.loads(capture.read_bytes())
process=source["producer"] if "producer" in source else int(source["run"].split("-")[1])
def live():
    import os
    try:os.kill(process,0)
    except ProcessLookupError:return False
    return True
ended=None
while True:
    for receipt in (ticket/"🗑️generated/accepted").glob("*/release-source.json"):
        facts=json.loads(receipt.read_bytes())
        if facts.get("source")!=source["rowsSha256"]:continue
        binary=receipt.with_name(facts["binary"]["name"])
        if identify(binary)["sourceDigest"]!=source["rowsSha256"]:raise ValueError(binary)
        print(binary,flush=True)
        sys.exit(subprocess.call(["repo","--lang=en","capacity","run","--memory=2048","--cpu=1","--","repo","--lang=en","tools","exec","--light","python","--",ticket/"qualify-control-plane-successor.py",binary,capture,build,baseline,previous,volume,bun,dependencies]))
    if not live():
        ended=time.monotonic() if ended is None else ended
        if time.monotonic()-ended>90:raise SystemExit("Release process ended without a frozen matching executable")
    time.sleep(3)
