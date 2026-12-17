"""🚦 Link the live serve journal and log-follow handler against exact q9 archives."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
serve = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve").resolve(strict=True)
compiler, sdk, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])

def archive(crate, fingerprint):
    return (lane / crate / fingerprint / "out" / f"lib{crate}-{fingerprint}.rlib").resolve(strict=True)

def receipt(library):
    record = json.loads(library.with_suffix(".rmeta.semio-deps").read_text())
    assert record["version"] == 1
    return dict(record["dependencies"])

serde = archive("serde", "9b63bc49d3a74688")
serde_json = archive("serde_json", "4996d5e773674368")
serde_dependencies, json_dependencies = map(receipt, (serde, serde_json))
core = next(key for key in serde_dependencies if key.startswith("serde_core-"))
assert serde_dependencies[core] == json_dependencies[core]
assert any(key.startswith("serde_derive-") for key in serde_dependencies)

target = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
fixture = serve / "🧪️tests/🧫️fixtures/logs-journal.json"
source = (ticket / "serve-log-journal-probe.rs").read_text()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="serve-log-", dir=generated) as directory:
    work = Path(directory)
    source_file, executable = work / "probe.rs", work / "probe"
    modules = {"JOURNAL_PATH": "🧮️core/🦀️.rs", "LOGS_PATH": "⌨️command/📜️logs/🦀️.rs"}
    for marker, relative in modules.items():
        source = source.replace(marker, json.dumps(str(serve / relative), ensure_ascii=False))
    source_file.write_text(source)
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": str(work)}
    search = ["-Ldependency=" + str(path) for path in sorted(lane.glob("*/*/out")) if path.is_dir()]
    externs = [f"--extern={name}={path}"
               for name, archive_path in (("serde", serde), ("serde_json", serde_json))
               for path in (archive_path, archive_path.with_suffix(".rmeta").resolve(strict=True))]
    command = [compiler, "--edition=2021", "-Cdebuginfo=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
               "-Clinker=" + str(target.parent / "bin/rust-lld"), *search, *externs, source_file, "-o", executable]
    compiled = subprocess.run(command, env=env, timeout=30)
    if compiled.returncode:
        raise SystemExit(compiled.returncode)
    for row in json.loads(fixture.read_text()):
        result = subprocess.run([executable, work / row["name"], fixture, row["name"]], env=env,
                                check=True, capture_output=True, text=True, timeout=5)
        assert not result.stderr, result.stderr
        assert result.stdout.splitlines() == row["output"], result.stdout
        print(row["name"], "drained the journal-selected file")
