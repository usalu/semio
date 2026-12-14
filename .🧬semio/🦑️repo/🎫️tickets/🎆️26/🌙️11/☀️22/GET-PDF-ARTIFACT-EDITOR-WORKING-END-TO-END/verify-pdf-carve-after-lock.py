'''🔬 Verify the staged PDF editor graph after its managed lock run succeeds.'''
import json
from pathlib import Path
import subprocess
import sys
import time

PACKAGE = "semio-hub-stdio-pdf-1-7-editors-component"
DECLARATION = "semio-s-artifact-stdio-pdf-declaration"
AGGREGATE = "semio-s-artifact-stdio-pdf"


def wait_for_lock(run_id, timeout=900):
    '''⏱️ Follow the repository run ledger to the exact lock result.'''
    ledger = Path(".cache/f/runs") / run_id / "run.json"
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        try:
            row = json.loads(ledger.read_text())
        except (FileNotFoundError, json.JSONDecodeError):
            time.sleep(2)
            continue
        if row.get("finishedAtMs"):
            if row.get("exitCode") != 0:
                raise RuntimeError(f"Lock resolution ended with {row.get('exitCode')} for {run_id}")
            return
        time.sleep(2)
    raise TimeoutError(f"Lock resolution remains active for {run_id}")


def main(stage, lock_run):
    '''🚦 Check the exact Wasm closure before compiling the staged editor.'''
    wait_for_lock(lock_run)
    stage = stage.resolve(strict=True)
    physical_paths = (len(str(path).encode("utf-16-le")) // 2 for path in stage.rglob("*"))
    if max(physical_paths, default=0) > 256:
        raise ValueError(f"Staged build input exceeds the 256-character path budget: {stage}")
    prefix = ("repo", "stage", "cargo", str(stage), "--store=shared", "--configuration=prototype", "--")
    selected = ("--manifest-path", "🌎️hub/Cargo.toml", "--locked", "--target", "wasm32-wasip2", "-p", PACKAGE)
    result = subprocess.run(
        (*prefix, "tree", *selected, "--edges", "normal,build", "--prefix", "none", "--format", "{p}"),
        stdout=subprocess.PIPE,
        text=True,
    )
    print(result.stdout, flush=True)
    result.check_returncode()
    names = {line.strip().split()[0] for line in result.stdout.splitlines() if line.strip()}
    if not {PACKAGE, DECLARATION}.issubset(names) or AGGREGATE in names:
        findings = (f"component={PACKAGE in names}, declaration={DECLARATION in names}, "
                    f"aggregate={AGGREGATE in names}")
        raise ValueError(f"Unexpected staged editor dependencies: {findings}")
    print("Editor closure includes the declaration and excludes the aggregate PDF package.", flush=True)
    subprocess.run((*prefix, "check", *selected, "--lib", "--jobs", "1"), check=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]), sys.argv[2])
