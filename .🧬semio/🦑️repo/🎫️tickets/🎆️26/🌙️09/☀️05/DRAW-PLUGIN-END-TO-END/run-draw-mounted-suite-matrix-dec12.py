"""🧪 Run every mounted test independently so a retirement abort cannot hide other outcomes."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ticket=Path(sys.argv[1]).resolve()
scene=Path(sys.argv[2]).resolve()
generated=ticket/"🗑️generated"
manifest=scene/"🧵️mounted/📦️packages/🦀️rust"
runs={}
for title, relative in (("stage", "cr/mounted-test"),("composite-control", "composite-test/mounted-test")):
    binary=generated/relative
    assert binary.is_file()
    env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest)}
    listing=subprocess.run([str(binary),"--list"],env=env,text=True,capture_output=True,check=True,timeout=20).stdout
    cases=[row.removesuffix(": test") for row in listing.splitlines() if row.endswith(": test")]
    results={}
    for case in cases:
        out=subprocess.run([str(binary),case,"--exact","--test-threads=1","--nocapture"],env=env,text=True,capture_output=True,timeout=30)
        results[case]={"exit":out.returncode,"accepted":"1 passed; 0 failed" in out.stdout,
                       "failure":"\n".join(line for line in (out.stdout+"\n"+out.stderr).splitlines() if any(mark in line for mark in ("panicked at","Assertion","assertion","requires","expected","fatal","FAILED")))[:3500]}
    with binary.open("rb") as stream:
        digest=hashlib.file_digest(stream,"sha256").hexdigest()
    runs[title]={"executable":digest,"results":results}
    print(title,len(results),"passing",sum(value["accepted"] for value in results.values()),flush=True)
(generated/"draw-mounted-suite-matrix-dec12.json").open("x").write(json.dumps(runs,ensure_ascii=False,indent=2))
