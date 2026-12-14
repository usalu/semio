'''🧪 Probe the staged Cargo ingress after a fresh repo installation activates.'''
import json
import os
from pathlib import Path
import subprocess
import sys
import time


def run(stage, installation_run, prior_generation):
    '''🔑 Select the activated launcher for both the outer and nested repo invocation.'''
    ledger = Path(".cache/f/runs") / installation_run / "run.json"
    until = time.monotonic() + 1800
    while time.monotonic() < until:
        try:
            row = json.loads(ledger.read_text())
        except (FileNotFoundError, json.JSONDecodeError):
            time.sleep(4)
            continue
        if row.get("finishedAtMs"):
            if row.get("exitCode") != 0:
                raise RuntimeError(f"Managed installation ended with {row.get('exitCode')} for {installation_run}")
            break
        time.sleep(4)
    else:
        raise TimeoutError(f"Managed installation is still active for {installation_run}")
    root = Path.home() / ".local/share/semio/repo"
    active = json.loads((root / "current.json").read_text())["generation"]
    if active == prior_generation:
        raise ValueError(f"Managed installation completed without activating a new repo generation: {active}")
    binary = root / "g" / active / ("repo.exe" if os.name == "nt" else "repo")
    env = {**os.environ, "SEMIO_REPO_BINARY": str(binary), "PATH": str(binary.parent) + os.pathsep + os.environ["PATH"]}
    print(f"Probing Cargo with installed repo generation {active}", flush=True)
    subprocess.run((
        str(binary), "stage", "cargo", str(stage), "--store=shared", "--configuration=prototype", "--",
        "tree", "--manifest-path", "🌎️hub/Cargo.toml", "--offline", "--target", "wasm32-wasip2",
        "-p", "semio-hub-stdio-pdf-1-7-editors-component", "--depth", "1",
    ), env=env, check=True)


if __name__ == "__main__":
    run(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
