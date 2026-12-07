"""🪟️ Holds an independently locked Sourcing cut through dev launch and browser observation."""
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
OUTPUT = TICKET / "🗑️generated"
WORKSPACE = Path.cwd()
SCHEMA = WORKSPACE / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🧬️schema/🔣️.json"
SNAPSHOTS = WORKSPACE / "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"

def main(capture, attempt_name, acceptance_name, prior_owner, prior_pid, prior_started, prior_browser):
    probes = runpy.run_path(str(TICKET / "launch-retained-sourcing.py"))
    prior = probes["path_prefix"]
    capture, prefix, acceptance = map(prior, (capture, attempt_name, acceptance_name))
    cut, root = probes["verify_held_cut"](json.loads(capture.with_suffix(".log").read_text().splitlines()[-1]))
    probes["reuse_locked_targets"](root, cut["digest"], capture.with_suffix(".preflight.json"))
    floor = json.loads(SCHEMA.read_bytes())["definitions"]["Policy"]["const"]["minimumFreeBytes"]
    required = json.loads((root / ".snapshot.json").read_bytes())["bytes"] + floor
    script = "const [module,id,pid]=process.argv.slice(1);const {holdCheckoutSnapshotV1}=await import(module);await holdCheckoutSnapshotV1(process.cwd(),id,process.env,Number(pid));"
    subprocess.run(["repo","tools","exec","--light","bun","--","-e",script,str(SNAPSHOTS),root.name,str(os.getpid())],check=True,timeout=30)
    available = shutil.disk_usage(root).free
    command = ["repo","tools","exec","--light","python","--","-B",str(TICKET/"serve-sourcing-current-broker.py"),str(prefix),"--source-cut="+cut["digest"]]
    with prefix.with_suffix(".log").open("xb") as log:
        wrapper = subprocess.Popen(command,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
    prefix.with_suffix(".pid").open("x").write(f"{wrapper.pid}\n")
    birth = subprocess.check_output(["ps","-p",str(wrapper.pid),"-o","lstart="],text=True).strip()
    prefix.with_suffix(".birth").open("x").write(birth+"\n")
    for _ in range(100):
        try:
            launch = json.loads(prefix.with_suffix(".launch.json").read_bytes())
            break
        except (FileNotFoundError,json.JSONDecodeError):
            if wrapper.poll() is not None:
                raise RuntimeError("Dev wrapper exited before supervision")
            time.sleep(0.1)
    else:
        raise RuntimeError("Dev launch receipt unavailable")
    watch = ["repo","tools","exec","--light","bun","--",str(TICKET/"supervised-launch.ts"),str(acceptance),str(prefix.with_suffix(".exit")),str(launch["supervisor"]),str(launch["root"]),prior_owner,prior_pid,prior_started,prior_browser,"--source-cut="+cut["digest"]]
    with (OUTPUT/(attempt_name+"-acceptance.log")).open("xb") as log:
        observer = subprocess.Popen(watch,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
    (OUTPUT/(attempt_name+"-acceptance.pid")).open("x").write(f"{observer.pid}\n")
    undo = ["repo","tools","exec","--light","bun","--",str(TICKET/"arm-minimum-undo.ts"),acceptance_name,"minimum-availability-undo-cf-"+acceptance_name.removeprefix("a-r"),attempt_name]
    with (OUTPUT/(attempt_name+"-undo.log")).open("xb") as log:
        undo_observer = subprocess.Popen(undo,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
    (OUTPUT/(attempt_name+"-undo.pid")).open("x").write(f"{undo_observer.pid}\n")
    print(json.dumps({"root":launch["root"],"browserObserver":observer.pid,"undoObserver":undo_observer.pid,"available":available,"required":required}),flush=True)
    return wrapper.wait()

if __name__ == "__main__":
    raise SystemExit(main(*sys.argv[1:]))
