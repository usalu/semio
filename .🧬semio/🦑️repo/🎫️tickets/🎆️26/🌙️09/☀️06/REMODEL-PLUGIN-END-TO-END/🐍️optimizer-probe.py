"""🪶️ Optimizes the remodel component's optimizer input with each Binaryen variant, then times the browser run of each against the served module.

Usage (repo root), one variant per call, in the foreground process group and only with 6 GiB free: python3 -I <this file> optimize <o3|o3-inline> <input.wasm> (under 🗑️generated/build.lock), then python3 -I <this file> measure <served|o3|o3-inline>. A run ended by SIGTERM is not restarted detached."""
import os, re, resource, subprocess, sys, time
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
out = ticket / "🗑️generated" / "optimizer-probe"
tool = sorted(Path("/Volumes/SemioBuild/state/b/t/m/binaryen").glob("*/*/bin/wasm-opt"))[-1]
served = Path("/Volumes/SemioBuild/state/b/p/m/browser/release/modules/📸️remodel/semio_hub_remodel_component.core.wasm")
common = ["--low-memory-unused", "--strip-debug", "--strip-producers", "--enable-bulk-memory", "--enable-bulk-memory-opt", "--enable-call-indirect-overlong", "--enable-extended-const", "--enable-multivalue", "--enable-mutable-globals", "--enable-nontrapping-float-to-int", "--enable-reference-types", "--enable-sign-ext"]
variants = {"o3": ["-O3"], "o3-inline": ["-O3", "--flexible-inline-max-function-size=200", "--always-inline-max-function-size=30"]}

out.mkdir(parents=True, exist_ok=True)
os.chdir(root)
log = open(out / "log.txt", "a", buffering=1)
action, name = sys.argv[1], sys.argv[2]
pages = subprocess.check_output(["vm_stat"], text=True)
free = sum(int(re.search(rf"Pages {kind}:\s+(\d+)", pages)[1]) for kind in ("free", "inactive", "purgeable")) * int(re.search(r"page size of (\d+)", pages)[1])
if free < 6 << 30:
    sys.exit(f"only {free >> 20} MiB free, 6144 needed")
if action == "optimize":
    source = Path(sys.argv[3]).resolve()
    target = out / f"{name}.wasm"
    start = time.time()
    status = subprocess.call([tool, source, *variants[name], *common, "-o", target], stdout=log, stderr=log, env=dict(os.environ, BINARYEN_CORES="4"))
    peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss >> 20
    log.write(f"{name} status {status} {time.time() - start:.0f} s peak {peak} MiB size {target.stat().st_size if target.exists() else 0}\n")
else:
    module = served if name == "served" else out / f"{name}.wasm"
    env = dict(os.environ, PROBE_CORE=str(module), PROBE_OUT=f"opt-{name}", PROBE_PROFILE="", PROBE_SECONDS="200")
    status = subprocess.call(["node", ticket / "🐍️shard-profile.mjs"], env=env, stdout=log, stderr=log)
    log.write(f"{name} probe status {status} load {os.getloadavg()}\n")
sys.exit(status)
