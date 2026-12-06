"""⏳ Hold the exact checkout published by the identified release capture."""

import json
import os
from pathlib import Path
import re
import sys
import time

root, log = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
holder = Path(__file__).with_name("hold-qualifying-cut.ts")
deadline = time.monotonic() + 900
while time.monotonic() < deadline:
    matches = re.findall(r"^Snapshot ([a-f0-9]{12}) captured:", log.read_text(errors="replace"), re.MULTILINE)
    if matches:
        cut = matches[-1]
        receipt = json.loads((root/".cache/s"/cut/".snapshot.json").read_bytes())
        if receipt["origin"] != str(root) or not re.fullmatch(cut + r"[a-f0-9]{52}", receipt["digest"]):
            raise ValueError("The published Source is not bound to this release checkout")
        os.execvp("repo", ["repo","--lang=en","tools","exec","--light","node","--",
                           "--experimental-strip-types",str(holder),str(root),cut])
    time.sleep(1)
raise SystemExit("Release did not publish an exact Source before the hold deadline")
