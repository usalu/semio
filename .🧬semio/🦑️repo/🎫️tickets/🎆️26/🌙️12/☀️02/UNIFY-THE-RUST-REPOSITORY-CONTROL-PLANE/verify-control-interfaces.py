"""Verify the frozen public CLI and MCP surfaces against independent clients."""
from concurrent.futures import ThreadPoolExecutor
from release_subject import identify
from pathlib import Path
import json
import os
import tempfile
from time import monotonic
import subprocess
import sys

ticket = Path(__file__).resolve().parent
repo, candidate, root = (Path(arg).resolve() for arg in sys.argv[1:])
subject = identify(candidate)
digest = subject["binaryDigest"]
parent = ticket / "🗑️generated" / "control-interfaces" / digest
parent.mkdir(parents=True, exist_ok=True)
output = Path(tempfile.mkdtemp(dir=parent, prefix="run-"))
print(output, flush=True)
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
help_tests = modules / "⌨️cli/🧭️repo-cli/🌳️command-tree/🧪️tests/🟦️.ts"
graph_tests = modules / "📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/🟦️.ts"
checks = {
    "command-help": (["test", "./" + help_tests.as_posix()], {"SEMIO_TEST_NATIVE_HELP": str(candidate)}),
    "build-queries": (["test", "./" + (modules / "📚️library/🏗️build/🗂️queries/🧪️tests/🟦️.ts").as_posix()], {"SEMIO_NATIVE_REPO_QUERY_TEST_BIN": str(candidate)}),
    "graph-channel": (["test", "./" + graph_tests.as_posix()], {"SEMIO_TEST_GRAPH_WORKER": str(candidate)}),
}
for script in ("verify-guarded-bun-public.mjs", "verify-installed-tool.mjs", "verify-build-routes.mjs", "verify-case-mcp.mjs", "verify-mcp-sdk.mjs", "verify-mcp-roots.mjs", "verify-mcp-ticket-lifecycle.mjs"):
    checks[script] = ([ticket / script, candidate, root], {})

checks["public-cas-status"] = ([ticket / "verify-public-cas-status.ts", candidate], {})
checks["live-tool-inventory"] = ([ticket / "verify-live-tool-inventory.py", candidate], {})

def verify(item):
    name, (args, environment) = item
    tool = "python" if name == "live-tool-inventory" else "bun"
    if tool == "bun":
        args = ["--smol", *args]
    started = monotonic()
    with (output / (name + ".log")).open("xb") as stream:
        status = subprocess.run([repo, "tools", "exec", "--light", tool, "--", *args], cwd=root,
                              env={**os.environ, **environment}, stdout=stream, stderr=subprocess.STDOUT).returncode

    return {"exit": status, "seconds": round(monotonic() - started, 3)}

with ThreadPoolExecutor(max_workers=3) as pool:
    statuses = dict(zip(checks, pool.map(verify, checks.items())))
started = monotonic()
with (output / "startup.json").open("xb") as stdout, (output / "startup.log").open("xb") as stderr:
    run = subprocess.run(
        [candidate, "bench", "latency", "--root", root, "--commands=help,version", "--runs=7", "--json", "--strict"],
        cwd=root, env={**os.environ, "SEMIO_REPO_BINARY": str(candidate), "SEMIO_LANGUAGE": "en"},
        stdout=stdout, stderr=stderr,
    )
startup_ok = False
if run.returncode == 0:
    report = json.loads((output / "startup.json").read_bytes())
    rows = report["results"]
    startup_ok = [row["command"] for row in rows] == ["help", "version"] and all(
        row["status"] == "ran" and row["verdict"]["status"] == "ok" and len(row["samples"]) == 7
        and all(sample["exit"] == 0 for sample in row["samples"]) for row in rows
    )
statuses["startup"] = {"exit": run.returncode or int(not startup_ok), "seconds": round(monotonic() - started, 3)}
final_subject = identify(candidate)
result = {"candidate": str(candidate), "subject": subject, "finalSubject": final_subject, "checks": statuses}
(output / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
for name, check in statuses.items():
    print(name, check["exit"], check["seconds"])
sys.exit(int(final_subject != subject or any(check["exit"] for check in statuses.values())))
