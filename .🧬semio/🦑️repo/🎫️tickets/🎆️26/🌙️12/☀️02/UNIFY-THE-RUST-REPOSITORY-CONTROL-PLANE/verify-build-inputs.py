"""🧪 Compare real Semio inputs output with and without the native projector."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = next(parent for parent in TICKET.parents if (parent / "Cargo.toml").exists())

def check(gate, expected, language, override=None, state=None):
    env = dict(os.environ, SEMIO_REPO_PROFILE="1", SEMIO_BUILD_SERVICE="off")
    env.pop("SEMIO_ADMITTED_GRAPH_WORKER", None)
    env.pop("SEMIO_TOOL_REPO", None)
    if state is not None:
        env.update(SEMIO_MACHINE_STATE_DIRECTORY=str(state), SEMIO_SERVICE_LAUNCHD="off")
    if override is not None:
        env.update(SEMIO_ADMITTED_GRAPH_WORKER="1", SEMIO_TOOL_REPO=str(override))
    name = f"public-inputs-{expected}-{language}"
    with (GENERATED / f"{name}.out").open("wb") as output, (GENERATED / f"{name}.log").open("wb") as diagnostics:
        process = subprocess.Popen([gate, f"--lang={language}", "--tool=semio", "inputs", os.environ.get("SEMIO_INPUT_VERIFY_TARGET", "@semio-tech/repo-cli-rs:build")], cwd=ROOT, env=env, stdout=output, stderr=diagnostics, start_new_session=True)
        try:
            status = process.wait(200)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(process.pid, signal.SIGINT)
            except ProcessLookupError:
                pass
            try:
                status = process.wait(20)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                status = process.wait()
    log = (GENERATED / f"{name}.log").read_text(errors="replace")
    if status != 0:
        raise RuntimeError(f"{name} exited with {status}\n{log[-1800:]}")
    assert any("inputs.projection" in line and line.endswith("\t" + expected) for line in log.splitlines()), log[-1800:]
    result = (GENERATED / f"{name}.out").read_bytes()
    assert json.loads(result), result[:120]
    return result

if __name__ == "__main__":
    native, fallback = map(Path, sys.argv[1:3])
    override = Path(sys.argv[3]) if len(sys.argv) > 3 and sys.argv[3] != "-" else None
    state = Path(sys.argv[4]) if len(sys.argv) > 4 else None
    rust = check(native, "rust", "en", override, state)
    retained = check(fallback, "typescript", "de", state=state)
    assert rust == retained
    print(f"Verified exact public inputs JSON ({len(rust)} bytes) and projection provenance.")
