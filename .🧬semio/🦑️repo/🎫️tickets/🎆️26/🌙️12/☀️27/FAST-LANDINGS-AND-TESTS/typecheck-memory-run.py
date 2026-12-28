"""Starts the entry of typecheck-memory-stage (`stageTypecheckV1`, no injected ports) on the live checkout, before it has landed.

usage: repo capacity run --memory=5120 -- python3 -I typecheck-memory-run.py [<stage>] [--load-only]

<stage> (default typecheck-memory-probe-stage) is the stage that is checked. The code that checks comes from typecheck-memory-stage above check-group-1b-stage
(skipped once that folder is gone); it is laid with its import closure into a folder of its own, removed afterwards. Nothing is written on live.
--load-only only proves that the laid code loads. Exit 0: the probe gave the expected verdict (or the code loads), 1: it did not.
"""
import glob, os, re, shutil, subprocess, sys

LIVE = os.path.abspath(__file__).split("/.🧬semio/")[0] + "/"
HOME = os.path.expanduser("~/")
STAGES = HOME + ".local/share/semio/"
RUN = HOME + ".l/fl-day/typecheck-memory-run-%d/" % os.getpid()
LIBRARY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
BUN = sorted(glob.glob(HOME + "Library/Caches/semio/runtimes/bun/90987a3a*/bun"))
arguments = [word for word in sys.argv[1:] if word != "--load-only"]
load_only = "--load-only" in sys.argv
stage = STAGES + (arguments[0] if arguments else "typecheck-memory-probe-stage")

DRIVE = """import {stageTypecheckV1} from "./%sLIBRARY/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
const begin=Date.now(),say=(line:string)=>console.log(`[${Math.round((Date.now()-begin)/1000)} s] ${line}`);
if(process.env.LOAD_ONLY){console.log("LOADS "+typeof stageTypecheckV1);process.exit(0);}
const result=await stageTypecheckV1({root:process.env.LIVE_ROOT!,directory:process.env.DRIVE_STAGE!,files:[],language:"en",environment:process.env,notice:say});
for(const line of result.lines)say(line.slice(0,300));
say(JSON.stringify({status:result.status,seconds:result.seconds,overlay:result.overlay,bun:Bun.version}));
const has=(...words:string[])=>result.lines.some(line=>!line.startsWith("Already on live")&&words.every(word=>line.includes(word)));
const expected={failed:result.status==="failed",noOverlay:result.overlay==="",missingExport:has("🔏️configuration/","TS2305"),drift:has("probeUndeclaredV1"),importer:has("🛂️capacity/🟦️.ts","TS2554"),importerTest:has("🛂️capacity/🧪️tests/","TS2554")};
if(process.env.DRIVE_STAGE!.endsWith("typecheck-memory-probe-stage")){const met=Object.values(expected).every(Boolean);say((met?"MATCH ":"DIFFERENT ")+JSON.stringify(expected));process.exit(met?0:1);}
""".replace("%sLIBRARY/", LIBRARY)

def tree(name):
    top = STAGES + name + "/tree/"
    return {os.path.relpath(os.path.join(folder, file), top): os.path.join(folder, file) for folder, _, files in os.walk(top) for file in files}

above = {**tree("check-group-1b-stage"), **tree("typecheck-memory-stage")}
source = lambda path: above.get(path) or (LIVE + path if os.path.isfile(LIVE + path) else None)
imports = re.compile(r"""(?:from\s*|import\s*\(\s*|^import\s*)["'](\.{1,2}/[^"'?#]*)["']""", re.M)
queue = list(above) + [file for file in os.listdir(LIVE) if os.path.isfile(LIVE + file)]
queue += [os.path.normpath(found) for found in re.findall(r'"(\.{1,2}/[^"]+\.[cm]?[jt]s)"', open(LIVE + "bunfig.toml", encoding="utf-8").read())]
queue += [os.path.relpath(os.path.join(folder, file), LIVE) for folder, _, files in os.walk(LIVE + LIBRARY.replace("📚️library/", "🚀️launcher")) for file in files]
laid = set()
while queue:
    path = queue.pop()
    if path in laid or source(path) is None:
        continue
    laid.add(path)
    for sibling in ("🔣️.json", "📖️texts/🔣️.json", "🧬️schema/🔣️.json"):
        queue.append(os.path.join(os.path.dirname(path), sibling))
    if path.endswith((".ts", ".mjs", ".js")):
        for found in imports.finditer(open(source(path), encoding="utf-8").read()):
            target = os.path.normpath(os.path.join(os.path.dirname(path), found.group(1)))
            queue.extend(candidate for candidate in (target, target + ".ts", target + ".json") if source(candidate))
try:
    for path in laid:
        os.makedirs(os.path.dirname(RUN + path), exist_ok=True)
        shutil.copyfile(source(path), RUN + path)
    os.symlink(LIVE + "node_modules", RUN + "node_modules")
    open(RUN + "drive.ts", "w", encoding="utf-8").write(DRIVE)
    environment = {key: value for key, value in os.environ.items() if key not in ("SEMIO_MACHINE_STATE_DIRECTORY", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT")}
    environment.update(SEMIO_REPO_SELF_REINSTALL="off", NO_COLOR="1", LIVE_ROOT=LIVE.rstrip("/"), DRIVE_STAGE=stage)
    if load_only:
        environment["LOAD_ONLY"] = "1"
    print(len(laid), "files laid in", RUN, flush=True)
    code = subprocess.call(["/usr/bin/time", "-l", "nice", BUN[0], RUN + "drive.ts"], cwd=RUN, env=environment)
finally:
    if os.path.islink(RUN + "node_modules"):
        os.unlink(RUN + "node_modules")
    shutil.rmtree(RUN, ignore_errors=True)
sys.exit(code)
