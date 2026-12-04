"""🧪 Verify the maintained machine-output adapter over an actual blocked OS pipe."""
import array
import fcntl
import json
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import termios
import time

checkout, volume, bun = map(Path, sys.argv[1:])
owner = checkout / "🧰️framework/🔨️modules/🏃️process/🏗️build"
paths = ["📤️output/🟦️.ts", "📤️output/🔣️.json", "📜️run-record/🧵️tee/🟦️.ts", "📜️run-record/🧬️schema/🔣️.json"]
driver = '''import {withInterruptibleMachineOutputV1} from "./📤️output/🟦️.ts";
const control=new AbortController();
const interrupt=()=>control.abort(new Error("SIGINT"));
process.once("SIGINT",interrupt);
const cancelled=new Promise((_,reject)=>control.signal.addEventListener("abort",()=>reject(control.signal.reason),{once:true}));
try {
 await withInterruptibleMachineOutputV1(control.signal,async sink=>{
  for(let turn=0;turn<128;turn++){
   control.signal.throwIfAborted();
   await Promise.race([
    new Promise((resolve,reject)=>sink.write("界x".repeat(2048),error=>error?reject(error):resolve())),
    cancelled,
   ]);
  }
 });
} catch(error){if(!control.signal.aborted)throw error;process.exitCode=130;}
finally{process.removeListener("SIGINT",interrupt);}
'''
with tempfile.TemporaryDirectory(prefix="op-", dir=volume) as scratch:
    root = Path(scratch)
    for name in paths:
        target = root / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((owner / name).read_bytes())
    fixture = root / "probe.ts"
    fixture.write_text(driver, encoding="utf-8")
    expected = "界x".encode() * (128 * 2048)
    for action in ("interrupt", "drain"):
        with subprocess.Popen([bun, fixture], cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0) as child:
            try:
                queued = array.array("i", [0])
                deadline = time.monotonic() + 10
                while time.monotonic() < deadline and child.poll() is None:
                    fcntl.ioctl(child.stdout, termios.FIONREAD, queued, True)
                    if queued[0] >= 16384:
                        break
                    time.sleep(.02)
                assert queued[0] >= 16384 and child.poll() is None
                time.sleep(.2)
                started = time.monotonic()
                if action == "interrupt":
                    child.send_signal(signal.SIGINT)
                    assert child.wait(timeout=2) == 130
                    data = child.stdout.read()
                    assert 0 < len(data) < len(expected) and expected.startswith(data)
                else:
                    data, stderr = child.communicate(timeout=10)
                    assert child.returncode == 0 and not stderr and data == expected
                print(json.dumps({"action": action, "status": child.returncode, "queuedBytes": queued[0],
                                  "bytes": len(data), "elapsedMs": round((time.monotonic()-started)*1000,1)}))
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
