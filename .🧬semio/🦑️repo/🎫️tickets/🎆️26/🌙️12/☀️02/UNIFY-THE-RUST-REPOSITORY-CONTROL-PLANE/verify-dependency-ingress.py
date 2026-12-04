"""📥 Verify public dependency usage against both localized diagnostics and the native trace."""
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

root = Path.cwd()
binary = Path(sys.argv[1]).resolve()
build = next(root.glob("🧰️framework/*/*repo/*/*library/*build"))
contract = json.loads(next(build.glob("*schema/*dependencies.json")).read_bytes())
usage = contract["definitions"]["Usage"]["const"]
corpus = json.loads(next(build.glob("*invocation/*dependencies/*tests/🔣️.json")).read_bytes())
examples = [argv for argv in corpus["refused"] if argv[:1] == ["dependencies"] and all(chr(0) not in word for word in argv)]
examples += [
    ["dependencies", "sync", "--scope", "x" * 257],
    ["dependencies", "sync", "--scope", ".", "--scope", "."],
    ["dependencies", "sync", *(word for i in range(65) for word in ("--scope", str(i)))],
    ["dependencies", "lock", "--scope", "web", "--scope", "lib"],
    ["build", "dependencies", "ensure", "--all"],
    ["dependencies", "sync", "--", "--all"],
]
environment = dict(os.environ, SEMIO_REPO_PROFILE="1")
for key in ("SEMIO_BUILD_MODE", "SEMIO_BUILD_TOOL", "SEMIO_BUILD_GRAPH_POLICY", "SEMIO_BUILD_WORKERS",
            "SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SOURCE_SNAPSHOT", "SEMIO_SOURCE_SNAPSHOT_USED", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"):
    environment.pop(key, None)
samples = []
for words in examples:
    for language in ("en", "de"):
        started = time.monotonic()
        result = subprocess.run([binary, "--repo", root, "--lang=" + language, *words],
                                env=environment, cwd=root, capture_output=True, text=True, timeout=8)
        samples.append(1000 * (time.monotonic() - started))
        assert result.returncode == 2 and result.stdout == "", (words, result)
        assert usage[language] in result.stderr.splitlines(), (words, result.stderr)
        assert any("\tcli.native.served\t" in line and line.endswith("\tdependencies") for line in result.stderr.splitlines()), result.stderr
        assert "\tdoor.runtime\t" not in result.stderr, result.stderr
print(json.dumps({"publicInvocations":len(samples),"medianMs":round(statistics.median(samples),2),"maxMs":round(max(samples),2)}))
