import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import time

CASES = (
    "retained_pdf_source_routes_marker_and_next_page",
    "cancelled_pdf_source_retires_and_new_revision_replaces_old", "pdf_source_cancel_between_publication_turns_retires_output",
)

def digest_file(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()

def stage_identity(stage):
    digest = hashlib.sha256()
    digest.update((stage / "stage.json").read_bytes())
    tree = stage / "tree"
    files = sorted(path for path in tree.rglob("*") if path.is_file() and not path.is_symlink())
    if not files:
        raise ValueError("the PDF stage is empty")
    for path in files:
        digest.update(path.relative_to(tree).as_posix().encode("utf-8"))
        digest.update(bytes.fromhex(digest_file(path)))
    return digest.hexdigest()

def native_result(location):
    state = json.loads((location / "run.json").read_text(encoding="utf-8"))
    status = state.get("state")
    if status == "running":
        return False
    if status != "succeeded" and state.get("exitCode") != 0:
        raise ValueError(f"Native prerequisite ended with {status} / {state.get('exitCode')}")
    if state.get("exitCode") != 0:
        raise ValueError("Native prerequisite did not provide a successful exit")
    log = (location / "output.log").read_text(encoding="utf-8")
    missing = [case for case in CASES if not re.search(r"^test .*" + re.escape(case) + r" \.\.\. ok$", log, re.M)]
    if missing:
        raise ValueError(f"The terminal stage log did not prove these PDF Source laws: {', '.join(missing)}")
    return True

def run(ticket, run_id, name):
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,15}", name):
        raise ValueError("Choose a short unique capture name")
    if not re.fullmatch(r"\d{8}T\d{9}Z-\d+-[a-z0-9]+", run_id):
        raise ValueError("Native prerequisite must be a repository run ID")
    stage = ticket / "🗑️generated/s"
    output = ticket / "🗑️generated" / name
    location = Path(".cache/f/runs") / run_id
    identity = stage_identity(stage)
    if output.exists():
        raise ValueError("The Wasm capture output is already present")
    print(f"Watching {run_id} for the staged PDF Source laws", flush=True)
    while not native_result(location):
        time.sleep(8)
    if stage_identity(stage) != identity:
        raise ValueError("The staged input changed after the native prerequisite was selected")
    print(f"Verified all native Source laws. Capturing staged Wasm in {output}", flush=True)
    subprocess.run([sys.executable, str(ticket / "capture-staged-pdf-editor.py"), str(ticket), str(stage), str(output)], check=True)
    if stage_identity(stage) != identity:
        raise ValueError("The staged input changed during Wasm capture")
    subprocess.run([sys.executable, str(ticket / "materialize-captured-pdf-editor.py"), str(ticket), str(output), name + "-editor"], check=True)

if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: pdf-capture-after-native.py <ticket> <repo-stage-run-id> <capture-name>")
    run(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
