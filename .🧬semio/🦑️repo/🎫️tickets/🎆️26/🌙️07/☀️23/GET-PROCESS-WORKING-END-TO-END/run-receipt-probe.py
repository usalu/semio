from pathlib import Path
import json
import os
import subprocess

root = Path(__file__).resolve().parents[7]
ticket = Path(__file__).resolve().parent
output = ticket / "🗑️generated" / "native-receipt-probe"
output.mkdir(parents=True, exist_ok=True)
token = "65ec96bf3b5a85236c7fe29a84440e18"
environment = dict(os.environ)
environment.update({
    "SEMIO_LANGUAGE": "en",
    "SEMIO_SOURCE_SNAPSHOT_MODE": "on",
    "SEMIO_SNAPSHOT_TERMINAL_REQUEST": json.dumps({"version": 1, "token": token}, separators=(",", ":")),
    "SEMIO_TEST_ARTIFACT_DIR": str(output),
    "SEMIO_TEST_FILE_RESULT": str(output / "result.json"),
})
path = "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧪️tests/🦀️.rs"
with (output / "stdout.log").open("wb") as stdout, (output / "stderr.log").open("wb") as stderr:
    process = subprocess.Popen(["repo", "test-file", "--json", path], cwd=root, env=environment, stdout=stdout, stderr=stderr)
    try:
        code = process.wait(timeout=150)
        outcome = {"exit": code, "timedOut": False}
    except subprocess.TimeoutExpired:
        process.terminate()
        try:
            code = process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            code = process.wait()
        outcome = {"exit": code, "timedOut": True}
(output / "outcome.json").write_text(json.dumps(outcome), encoding="utf-8")
print(json.dumps(outcome), flush=True)
