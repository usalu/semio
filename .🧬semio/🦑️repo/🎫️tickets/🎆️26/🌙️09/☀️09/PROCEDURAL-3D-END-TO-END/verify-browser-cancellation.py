"""🧪 Verify actual installed cancellation bytes, bounded retirement, and neighboring UInt64 keys."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket/"🗑️generated"
origin = os.environ.get("GEOMETRY_PREVIEW_URL","http://127.0.0.1:6024")
selected=set(sys.argv[1:] or ["brep","math"])
if not selected <= {"brep","math"}:raise ValueError("Unknown cancellation guest")
for kind, directory in (("brep","native-brep-module-current"),("math","native-math-module")):
    if kind not in selected:continue
    package = generated/directory
    receipt=json.loads((package/"🧾️receipt.json").read_bytes())
    assert receipt["pluginId"]=="flow-extension-"+kind
    with (generated/f"{kind}-original-cancel-origin.log").open("w") as stream:
        cmd=[sys.executable,ticket/"verify-served-brep.py"]
        if kind=="math":
            cmd.append("--math")
        subprocess.run([*cmd,package,origin],stdout=stream,stderr=subprocess.STDOUT,check=True)
    with (generated/f"{kind}-original-cancel-browser.log").open("w") as stream:
        subprocess.run(["repo","tools","exec","--light","bun","--",ticket/"compiled-brep-browser.mjs"],
                       env=dict(os.environ,SEMIO_LANGUAGE="en",GEOMETRY_CANCELLATION="1",GEOMETRY_PREVIEW_URL=origin,GEOMETRY_CAPABILITY_GROUP=kind),
                       stdout=stream,stderr=subprocess.STDOUT,check=True)
    print(kind,"passed",flush=True)
