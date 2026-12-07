"""🎛️ Drive the exact-source private dashboard and Repo through the existing keyboard fixture."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
fixture = ticket / "verify-dashboard-captured-run.ts"
driver = generated / "dashboard-real-task-reconnect"
hold_body = ticket / "native-task-fixture-body.ts"
cut = "706d83b4acab"
tag = cut + "-dashboard-local"
source = Path.cwd() / ".cache/s" / cut
stage = Path(json.loads((routes / (tag + "-stage-packages.log")).read_bytes())["root"])
stage_record = json.loads((stage / ".proof-source.json").read_bytes())
release = json.loads((routes / (cut + "-macos-private-subject.json")).read_bytes())
assert stage_record["sourceDigest"] == release["cut"] and Path(release["root"]) == source
assert len(sys.argv) == 3 and sys.argv[1] in ("precheck", "journey")
mode, attempt = sys.argv[1:]
assert attempt.isascii() and all(char.isalnum() or char == "-" for char in attempt)
output = routes / (tag + "-" + attempt)
output.mkdir(exist_ok=False)
repo_binary = Path(release["binary"])
namespace = {
    "SEMIO_PROOF_NATIVE_REPO": str(repo_binary), "SEMIO_PROOF_WATCH_CHECKOUT": str(stage),
    "SEMIO_QUALIFICATION_SOURCE_CUT": str(stage), "SEMIO_PROOF_WATCH_STAGED_SOURCE_SHA": release["cut"],
    "SEMIO_PROOF_CAPTURED_RUN": "1", "SEMIO_PROOF_CAPTURED_RUN_REUSE": "1",
    "SEMIO_PROOF_PHYSICAL_DEPENDENCIES": str(Path.cwd() / "node_modules"),
    "SEMIO_PRIVATE_REPOSITORY_PARENT": "/Volumes/semio-input-proof/n", "SEMIO_TEST_SANDBOX": "/Volumes/semio-input-proof",
    "SEMIO_NATIVE_STORAGE_BACKEND": "directory-partition", "SEMIO_RUNTIME_CACHE": str(Path.home() / "Library/Caches/semio/runtimes"),
    "SEMIO_TEST_ARTIFACT_DIR": str(output), "SEMIO_PROOF_DASHBOARD_PRECHECK": "1" if mode == "precheck" else "0",
}
subjects = {repo_binary: release["sha256"]}
if mode == "journey":
    dashboard = json.loads((routes / (tag + "-subject.json")).read_bytes())
    assert dashboard["source"] == release["source"]
    standalone = Path(dashboard["binary"])
    subjects.update({standalone: dashboard["sha256"], driver: "847cbd4fc83a035a07b7dcd30f7e5a21d5853b01863c9b374163694b3d91457c"})
    namespace.update(SEMIO_PROOF_DASHBOARD=str(standalone), SEMIO_PROOF_DASHBOARD_PTY=str(driver),
                     SEMIO_PROOF_HOLD_BODY=str(hold_body), SEMIO_PROOF_DASHBOARD_LANGS="en,de",
                     SEMIO_PROOF_TASK_WAIT_SECONDS="180", SEMIO_PROOF_DASHBOARD_FAILURE_EVIDENCE=str(output),
                     SEMIO_PROOF_DASHBOARD_REPLAY_EVIDENCE=str(output / "replay.json"))


def sha(path):
    """🔏️ Independently hash each actual executed fixture and binary."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


for path, digest in subjects.items():
    assert sha(path) == digest
observation = {str(path): sha(path) for path in (fixture, hold_body, stage / ".proof-source.json", stage / "bun.lock")}
env = dict(os.environ, **namespace)
command = ["repo", "--lang=en", "capacity", "run", "--memory=768", "--jobs=1", "--",
           "repo", "--lang=en", "tools", "exec", "--light", "bun", "--", "test", str(fixture)]
with (output / "run.log").open("xb") as log:
    status = subprocess.run(command, env=env, stdout=log, stderr=subprocess.STDOUT).returncode
for path, digest in {**subjects, **observation}.items():
    assert sha(Path(path)) == digest
record = {"exit": status, "cut": release["cut"], "root": str(stage), "sourceFiles": len(stage_record["files"]),
          "subjects": {str(path): digest for path, digest in subjects.items()}, "fixtureInputs": observation}
(output / "receipt.json").write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n")
print(output, flush=True)
sys.exit(status)
