from pathlib import Path
import json
import os
import subprocess

ticket = Path(__file__).parent
case = Path(".cache/b/o/m/tests/e2885f2bbe3d7a8b08e328b9/413a509b6d98c008")
host = "test-s-plugins-raster-artifacts-raster-standards-1-subsets-any-800d3c-🖨️mutate-raster-1-subject-rust"
manifest = case / "hosts" / host / "Cargo.toml"
source = Path("/Users/ueli/.lv/o/3f08/s/repo-4")
digest = "sha256:2d13bad041636fd9b5c597e7348f885481bce0cc607a11a2ff8c49739fc59e1f"
out = ticket / "🗑️generated/native-parity-2d13"
out.mkdir(parents=True, exist_ok=True)
stdout_file = out / "cargo.jsonl"
stderr_file = out / "cargo.stderr"

def confirm_source():
    receipt = json.loads(source.with_suffix(".receipt.json").read_bytes())
    lane = json.loads(source.with_suffix(".lane.json").read_bytes())
    assert receipt["snapshotRoot"] == str(source) and receipt["consistent"] is True
    assert receipt["digest"] == digest
    assert receipt["generation"] == lane["generation"] == lane["cutGeneration"] == 513
    assert str(source) in manifest.read_text()

confirm_source()
env = {**os.environ, "SEMIO_LANGUAGE": "en", "RUST_MIN_STACK": "67108864", "CARGO_INCREMENTAL": "0"}
env.pop("SEMIO_HOST_CAPACITY", None)
command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--",
           "build", "--manifest-path", str(manifest.resolve()), "-p", "semio-test-host--mutate-raster-1",
           "--bin", "host", "--message-format", "json", "--features", "sut"]
print("Building the recorded Raster case host", manifest, flush=True)
with stdout_file.open("wb") as stdout, stderr_file.open("wb") as stderr:
    result = subprocess.run(command, env=env, stdout=stdout, stderr=stderr)
confirm_source()
errors = 0
with stdout_file.open(errors="replace") as stdout:
    for line in stdout:
        if not line.startswith("{"):
            continue
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        message = event.get("message", {})
        if event.get("reason") == "compiler-message" and message.get("level") == "error":
            print(message.get("rendered") or message["message"], flush=True)
            errors += 1
            if errors == 6:
                break
if not errors and result.returncode:
    with stderr_file.open("rb") as stderr:
        stderr.seek(max(0, stderr_file.stat().st_size - 4000))
        print(stderr.read().decode(errors="replace"), flush=True)
print("Recorded host compiler exit", result.returncode, flush=True)
raise SystemExit(result.returncode)
