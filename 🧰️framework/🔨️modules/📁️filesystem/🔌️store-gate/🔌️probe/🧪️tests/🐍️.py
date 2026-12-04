"""🚪️ Observes natural terminal status with a real POSIX FIFO whose blocking reader has no writer."""
import json
import os
import subprocess
import sys
import tempfile

runtime, module, deadline, limit = sys.argv[1:]
with tempfile.TemporaryDirectory(prefix="semio-store-probe-") as directory:
    fifo = os.path.join(directory, "unopened")
    os.mkfifo(fifo)
    work = 'import {openSync} from "node:fs"; self.onmessage=({data})=>{self.postMessage("statted");openSync(data,"r");};'
    source = f"import {{probeStoreAccessV1}} from {json.dumps(module)};console.log(await probeStoreAccessV1({json.dumps(fifo)},{int(deadline)},{json.dumps(work)}));"
    result = subprocess.run([runtime, "-e", source], capture_output=True, text=True, timeout=int(limit) / 1000)
    if result.stderr:
        sys.stderr.write(result.stderr)
    print(json.dumps({"status": result.returncode, "access": result.stdout.strip()}))
