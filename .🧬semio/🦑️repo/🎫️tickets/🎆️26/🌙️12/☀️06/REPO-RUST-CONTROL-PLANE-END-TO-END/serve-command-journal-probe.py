"""🚦 Run the real Rust serve command against neutral status, wait and list fixtures."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
serve = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve").resolve(strict=True)
compiler, sdk, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])

def archive(crate, fingerprint):
    name = crate if crate == "serde_json" else crate.replace("_", "-")
    return (lane / name / fingerprint / "out" / f"lib{crate}-{fingerprint}.rlib").resolve(strict=True)

libraries = {
    "serde": "9b63bc49d3a74688",
    "serde_json": "4996d5e773674368",
    "semio_framework_repo_js_regex": "2d4fc03e96db7cd7",
    "semio_framework_runtime_language": "09979e23d6abb77a",
}
policy = json.loads((serve / "🧬️schema/🔣️.json").read_text())["definitions"]["Policy"]["const"]
cases = json.loads((serve / "🧪️tests/🧫️fixtures/command-views.json").read_text())
target = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
source = (ticket / "serve-command-journal-probe.rs").read_text()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="serve-view-", dir=generated) as directory:
    work = Path(directory)
    source_file, executable = work / "probe.rs", work / "probe"
    source_file.write_text(source.replace("SERVE_COMMAND_PATH",
        json.dumps(str(serve / "⌨️command/🦀️.rs"), ensure_ascii=False)))
    checkout = work / "views"
    for row in cases:
        state = checkout / row["name"]
        state.mkdir(parents=True)
        log = state / "recorded.log"
        log.write_text("x" * 27)
        events = [{"kind": "started", "atMs": 1000, "name": row["name"], "argv": ["repo"],
                   "supervisorPid": 42, "logFile": str(log)}, *row["events"]]
        (state / policy["journalFile"]).write_text("".join(json.dumps(event) + "\n" for event in events))
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": str(work), "SERVE_PROBE_ROOT": str(checkout)}
    search = ["-Ldependency=" + str(path) for path in sorted(lane.glob("*/*/out")) if path.is_dir()]
    externs = [f"--extern={name}={path}"
               for name, fingerprint in libraries.items()
               for path in (archive(name, fingerprint), archive(name, fingerprint).with_suffix(".rmeta").resolve(strict=True))]
    command = [compiler, "--edition=2021", "-Cdebuginfo=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
               "-Clinker=" + str(target.parent / "bin/rust-lld"), *search, *externs, source_file, "-o", executable]
    compiled = subprocess.run(command, env=env, timeout=30)
    if compiled.returncode:
        raise SystemExit(compiled.returncode)

    def serve_command(*words):
        return subprocess.run([executable, "serve", *words], capture_output=True, text=True, env=env, timeout=5)

    database = sqlite3.connect(":memory:")
    for row in cases:
        status = serve_command("status", row["name"], "--json")
        assert status.returncode == row["status"], (row, status.stdout, status.stderr)
        record = json.loads(status.stdout)
        assert (record["name"], record["phase"], record["logBytes"]) == (row["name"], row["phase"], 27), record
        text = serve_command("status", row["name"])
        for expected in [row["name"], *row["contains"]]:
            assert expected in text.stdout, (expected, text.stdout)
        waited = serve_command("wait", row["name"], "--timeout=0.01", "--json")
        assert waited.returncode == row["wait"], (row, waited.stdout, waited.stderr)
        assert json.loads(waited.stdout)["phase"] == row["phase"], waited.stdout
        if row["wait"] == 3:
            assert json.loads(waited.stdout)["timeout"] is True, waited.stdout
            timeout_text = serve_command("wait", row["name"], "--timeout=0.01")
            assert timeout_text.returncode == 3 and row["phase"] in timeout_text.stdout, timeout_text.stdout
        print(row["name"], "status and wait")
    listed = serve_command("list", "--json")
    ordered = database.execute("SELECT value ->> 'name', value ->> 'phase' FROM json_each(?) ORDER BY 1", (json.dumps(cases),)).fetchall()
    assert listed.returncode == 0 and [(record["name"], record["phase"]) for record in json.loads(listed.stdout)["serves"]] == ordered
    print("list order and phases match SQLite")
