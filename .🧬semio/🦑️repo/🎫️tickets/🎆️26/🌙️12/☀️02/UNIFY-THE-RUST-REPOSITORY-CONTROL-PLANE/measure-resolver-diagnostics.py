"""📦 Compare diagnostic and execution projections using the linked Rust resolver."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
deps = generated / "entry/debug/deps"
domain = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools")
fixture = json.loads((domain / "🧪️tests/🔎️resolve/package-roots.json").read_text())["earlyMatch"]
libs = sorted(deps.glob("libsemio_framework_tool_registry-*.rlib"), key=lambda p:p.stat().st_mtime_ns, reverse=True)
with tempfile.TemporaryDirectory(prefix="trace-", dir=generated) as directory:
    workspace = Path(directory)
    output = workspace / "trace"
    for library in libs:
        result = subprocess.run([shutil.which("rustc"), "--edition=2024", "-O", ticket / "measure-resolver-diagnostics.rs",
            "--extern", "semio_framework_tool_registry=" + str(library), "-L", "dependency=" + str(deps), "-o", output],
            text=True, capture_output=True)
        if result.returncode == 0:
            break
    else:
        raise RuntimeError("Current compiled Rust resolver required: " + result.stderr[-500:])
    for index in range(fixture["installations"]):
        (workspace / ".cache/b/t/m/nx" / str(index).zfill(fixture["nameWidth"])).mkdir(parents=True)
    result = {}
    for mode in ("command", "inspect"):
        used, attempts = map(int, subprocess.check_output([output, workspace, mode], text=True).split())
        result[mode] = dict(allocatedBytes=used, attemptedLocations=attempts)
    assert result["command"]["attemptedLocations"] == 0
    assert result["inspect"]["attemptedLocations"] == fixture["installations"] + 3
    assert result["command"]["allocatedBytes"] < result["inspect"]["allocatedBytes"]
    result["libSha256"] = hashlib.sha256(library.read_bytes()).hexdigest()
    (generated / "routes" / ("resolver-diagnostic-allocations-" + sys.argv[1] + ".json")).write_text(json.dumps(result, indent=2))
    print(result)
