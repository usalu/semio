"""Verify the frozen public CLI and MCP surfaces against independent clients."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from release_subject import identify
from pathlib import Path
import json
import os
import tempfile
from time import monotonic
import subprocess
import sys

ticket = Path(__file__).resolve().parent
arguments = ArgumentParser(description=__doc__)
for name in ("repo", "candidate", "root"):
    arguments.add_argument(name, type=Path)
arguments.add_argument("cut", nargs="?", type=Path)
arguments.add_argument("--physical-fixtures", type=Path)
arguments.add_argument("--bun", type=Path)
arguments.add_argument("--node", type=Path)
arguments.add_argument("--python", type=Path)
options = arguments.parse_args()
repo, candidate, root = (path.resolve(strict=True) for path in (options.repo, options.candidate, options.root))
cut = options.cut.resolve(strict=True) if options.cut else root
physical = options.physical_fixtures.resolve(strict=True) if options.physical_fixtures else None
if physical is None and (options.bun or options.node or options.python):
    arguments.error("Explicit client runtimes require a physical fixture stage")
subject = identify(candidate)
if cut != root:
    snapshot = json.loads((cut / ".snapshot.json").read_bytes())
    if Path(snapshot["origin"]) != root or snapshot["digest"] != subject["sourceDigest"]:
        raise ValueError("Selected fixture checkout differs from the verified release source")
fixture_source = cut
staged_receipt = None
if physical and (physical / "source" / "interface-source.json").is_file():
    fixture_source = physical / "source"
    manifest = json.loads((fixture_source / "interface-source.json").read_bytes())
    staged_receipt = manifest["snapshot"]["digest"]
    if cut != root and manifest["snapshot"] != snapshot:
        raise ValueError("Physical test Source differs from the verified release source")
    for path, digest in manifest["files"].items():
        material = fixture_source / path
        if not material.resolve(strict=True).is_relative_to(fixture_source) or material.is_symlink() or sha256(material.read_bytes()).hexdigest() != digest:
            raise ValueError(f"Staged interface Source changed: {path}")
digest = subject["binaryDigest"]
parent = ticket / "🗑️generated" / "control-interfaces" / digest
parent.mkdir(parents=True, exist_ok=True)
output = Path(tempfile.mkdtemp(dir=parent, prefix="run-"))
print(output, flush=True)
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
help_tests = modules / "⌨️cli/🧭️repo-cli/🌳️command-tree/🧪️tests/🟦️.ts"
graph_tests = modules / "📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/🟦️.ts"
drivers = physical or output
driver_tests = {"graph-channel"}
if physical is not None or cut != root:
    driver_tests.update({"command-help", "build-queries"})
fixture_digests = {}

def fixture(name):
    source = (ticket / name).read_bytes()
    path = (physical or ticket) / name
    if physical is not None and not path.exists():
        with path.open("xb") as staged:
            staged.write(source)
    if physical is not None and (path.is_symlink() or path.read_bytes() != source):
        raise ValueError(f"Staged fixture differs from authored bytes: {name}")
    fixture_digests[name] = sha256(source).hexdigest()
    return path

def test_path(name, source):
    if name not in driver_tests:
        return "./" + source.as_posix()
    driver = drivers / f"{name}.test.ts"
    driver.write_text(
        "process.chdir(" + json.dumps(str(root)) + ");\nawait import(" + json.dumps((fixture_source / source).as_uri()) + ");\n",
        encoding="utf-8",
    )
    return "./" + driver.name

checks = {
    "command-help": (["test", test_path("command-help", help_tests)], {"SEMIO_TEST_NATIVE_HELP": str(candidate)}),
    "build-queries": (["test", test_path("build-queries", modules / "📚️library/🏗️build/🗂️queries/🧪️tests/🟦️.ts")], {"SEMIO_NATIVE_REPO_QUERY_TEST_BIN": str(candidate)}),
    "graph-channel": (["test", test_path("graph-channel", graph_tests)], {"SEMIO_TEST_GRAPH_WORKER": str(candidate)}),
}
for script in ("verify-guarded-bun-public.mjs", "verify-installed-tool.mjs", "verify-case-mcp.mjs", "verify-mcp-sdk.mjs", "verify-mcp-roots.mjs", "verify-mcp-ticket-lifecycle.mjs"):
    selected_root = fixture_source if physical and script == "verify-guarded-bun-public.mjs" else root
    tail = [] if script == "verify-mcp-roots.mjs" else [selected_root]
    checks[script] = ([fixture(script), candidate, *tail], {})
checks["verify-domain-mcp-roots.mjs"] = ([fixture("verify-mcp-roots.mjs"), candidate, "--json"], {})
fixture("verify-mcp-cursor-wire.mjs")
checks["verify-build-routes.mjs"] = ([fixture("verify-build-routes.mjs"), candidate, root, cut], {})
checks["public-cas-status"] = ([fixture("verify-public-cas-status.ts"), candidate], {"SEMIO_TEST_CAS_SOURCE": str(fixture_source)})
inventory_args = [fixture("verify-live-tool-inventory.py"), candidate, "--source", cut]
checks["live-tool-inventory"] = (inventory_args, {})

checks["mcp-dry-run"] = ([fixture("verify-mcp-dry-run-process.py"), candidate, cut, digest], {})
checks["mcp-dashboard-activity"] = ([fixture("verify-mcp-activity-headless.ts"), candidate], {"SEMIO_PROOF_ACTIVITY_SOURCE": str(fixture_source)})
checks["mcp-native-port"] = ([fixture("verify-mcp-port-process.py"), candidate, root, digest], {})
checks["mcp-stage-sdk"] = ([fixture("verify-mcp-stage-public.mjs"), candidate, root, (physical / "scratch" if physical else output), cut],
                           {"SEMIO_PROOF_MCP_SHA256": digest, "SEMIO_PROOF_MCP_GLOBAL_OPTIONS": "1"})

def verify(item):
    name, (args, environment) = item
    tool = "python" if name in ("live-tool-inventory", "mcp-dry-run", "mcp-native-port") else "bun"
    javascript_client = name.endswith(".mjs") and name != "verify-guarded-bun-public.mjs"
    runtime = options.python if tool == "python" else options.node if javascript_client else options.bun
    if tool == "bun" and not (javascript_client and runtime):
        args = ["--smol", *args]
    command = [repo, "--repo", root, "tools", "exec", "--light", tool, "--", *args] if runtime is None else [runtime, *args]
    cwd = drivers if name in driver_tests else root
    client_environment = {**os.environ, **environment}
    if physical:
        client_environment["NODE_PATH"] = str(physical / "node_modules")
        client_environment["SEMIO_TEST_ARTIFACT_DIR"] = str(physical / "🗑️generated")
    started = monotonic()
    with (output / (name + ".log")).open("xb") as stream:
        try:
            status = subprocess.run(command, cwd=cwd, env=client_environment, stdout=stream, stderr=subprocess.STDOUT, timeout=180).returncode
        except subprocess.TimeoutExpired:
            stream.write(b"Interface client timed out after 180 seconds\n")
            status = 124
    return {"exit": status, "seconds": round(monotonic() - started, 3)}

with ThreadPoolExecutor(max_workers=1 if physical else 3) as pool:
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
result = {"candidate": str(candidate), "subject": subject, "finalSubject": final_subject, "fixtureSourceDigest": staged_receipt, "fixtureDigests": fixture_digests, "checks": statuses}
(output / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
for name, check in statuses.items():
    print(name, check["exit"], check["seconds"])
sys.exit(int(final_subject != subject or any(check["exit"] for check in statuses.values())))
