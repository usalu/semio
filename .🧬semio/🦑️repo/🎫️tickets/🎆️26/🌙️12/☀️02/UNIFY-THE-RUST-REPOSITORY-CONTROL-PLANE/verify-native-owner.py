"""🧭 Compare the public Rust selector against the prior executable and an independent option parser."""
import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

prior, candidate, root = map(Path, sys.argv[1:])
fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧫️fixtures/🚪️entrypoint/build-owner.json"
parser = argparse.ArgumentParser(add_help=False, allow_abbrev=False, exit_on_error=False)
for flag in ("lang", "tool", "workers", "graph-policy"):
    parser.add_argument("--" + flag)
for row in json.loads(fixture.read_bytes()):
    try:
        _, words = parser.parse_known_args(row["args"])
    except argparse.ArgumentError:
        words = []
    if words[:1] == ["build"]:
        words = words[1:]
    owner = words[0] if words and not words[0].startswith("-") else "none"
    assert owner == row["owner"], row

queries = [
    ["doctor", "--build-routes", "--json"], ["--lang=de", "doctor", "--build-routes"],
    ["bench", "list"], ["conformance", "plan"], ["incremental", "list"], ["concurrency", "list", "--json"],
    ["--lang", "de", "conformance", "list"], ["--tool=semio", "tools", "list", "--json"],
    ["--version"], ["--help"],
]
env = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_WORKSPACE_ROOT=str(root))
def run(binary, args):
    p = subprocess.run([binary, *args], env=env, cwd=root, capture_output=True, timeout=30)
    assert p.returncode == 0, (args,p.stderr[-1024:])
    return (p.stdout,p.stderr)
for args in queries:
    old, new = run(prior,args), run(candidate,args)
    if "--build-routes" in args:
        old_report, new_report = json.loads(old[0]), json.loads(new[0])
        assert len(old_report["operations"]) == len(new_report["operations"])
        for before, after in zip(old_report["operations"], new_report["operations"]):
            if "nativeHandlers" not in before:
                assert isinstance(after.pop("nativeHandlers"),list)
        assert old_report == new_report and old[1] == new[1], args
    else:
        assert old == new, args
versions = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🧪️tests/🔖️version-contract/flags.json"
for row in json.loads(versions.read_bytes()):
    argv = row["args"]
    if row["version"]:
        options = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
        options.add_argument("--lang")
        options.add_argument("--version", "-V", action="store_true")
        parsed = options.parse_args(argv)
        assert parsed.version
        baseline = ["--version"] + (["--lang=" + parsed.lang] if parsed.lang else [])
        assert run(candidate, argv) == run(prior, baseline), argv
for binary in (prior, candidate):
    samples = []
    for _ in range(25):
        start = time.perf_counter_ns()
        run(binary,queries[0])
        samples.append((time.perf_counter_ns()-start)/1e6)
    print(binary.parent.name, "median ms", round(statistics.median(samples), 3))
print(len(queries),"public commands retained their prior fields and behavior; all owner vectors passed argparse")
