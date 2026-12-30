"""⏳ Waits for the shared native browser-site source before running the production owner."""

import json
import os
import runpy
import subprocess
import sys
import time
from pathlib import Path


root = Path.cwd()
ticket = Path(__file__).resolve().parent
framework = root / "🧰️framework/🛍️products"
repo_library = framework / "🦑️repo/🔨️modules/📚️library"
os_modules = framework / "💻️os/🔨️modules"
caller = repo_library / "🏗️build/📥️caller"
site = repo_library / "🎛️commands/🛠️dev/🌐️browser-site"
sources = (
    caller / "🎯️static-dispatch/🟦️.ts",
    caller / "🎯️static-task/🟦️.ts",
    caller / "🎯️flow-task/📬️receipt/📁️record/🟦️.ts",
    repo_library / "⚡️caching/📦️artifacts/👓️reading/📚️group/🎫️generation/🟦️.ts",
    site / "🟦️.ts",
    site / "🏗️run/🟦️.ts",
    site / "🎫️generation/🟦️.ts",
    os_modules / "🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts",
    os_modules / "🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🟦️.ts",
)
lock_module = repo_library / "⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts"
marker = "SEMIO_RELEASE_LOCK_GATE "
preflight = (
    "const policy=await import(process.argv[1]);let scopes=[];"
    "try{policy.requireJavascriptLocksInSyncV1(process.cwd(),undefined,process.env);}"
    "catch(error){const refusal=error?.cause;if(refusal?.purpose!==\"dependency-lock-refusal\"||refusal.kind!==\"stale\")throw error;"
    "scopes=refusal.scopes.map(scope=>scope.scope);}"
    "console.log(\"SEMIO_RELEASE_LOCK_GATE \"+JSON.stringify(scopes));"
)
status = 1
try:
    placement = sys.argv[1:]
    if placement not in ([], ["--compiler-placement=repository"]):
        raise ValueError("Invalid native release compiler placement")
    attempt_logs = runpy.run_path(str(ticket / "🐍️verify-and-install-native-remodel.py"))["release_attempt_logs"]
    logs = attempt_logs(ticket, os.environ.get("SEMIO_REMODEL_ATTEMPT"))
    environment = dict(os.environ, SEMIO_FLEET_GRAPH="off", SEMIO_GRAPH_FLEET_READ="off")
    previous = None
    stable = 0
    while stable < 2:
        missing = tuple(str(path.relative_to(root)) for path in sources if not path.is_file())
        stale = ()
        if not missing:
            result = subprocess.run(
                ["repo", "tools", "exec", "--light", "bun", "--", "-e", preflight, str(lock_module)],
                env=environment, stdout=subprocess.PIPE, text=True, check=True,
            )
            reports = [json.loads(line.removeprefix(marker)) for line in result.stdout.splitlines() if line.startswith(marker)]
            if len(reports) != 1 or not isinstance(reports[0], list) or not all(isinstance(scope, str) for scope in reports[0]):
                raise ValueError("One managed dependency lock report required")
            stale = tuple(reports[0])
        current = (missing, stale)
        if current != previous:
            print(f"Missing owner sources ({len(missing)}): {', '.join(missing)}", flush=True)
            print(f"Stale dependency scopes ({len(stale)}): {', '.join(stale)}", flush=True)
            previous = current
        stable = stable + 1 if not missing and not stale else 0
        if stable < 2:
            time.sleep(8)

    log = logs / "governed-native-browser-site.log"
    print(f"Starting the native browser-site owner. Log: {log}", flush=True)
    with log.open("xb") as output:
        status = subprocess.run(["repo", "./📜️script.ts", "dev", "browser-site", "remodel", "release", *placement],
                                env=environment, stdout=output, stderr=subprocess.STDOUT).returncode
except subprocess.CalledProcessError as error:
    status = error.returncode
    raise
except KeyboardInterrupt:
    status = 130
    raise
finally:
    print(f"Native browser-site owner exited {status}", flush=True)
raise SystemExit(status)
