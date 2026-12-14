'''🔒 Complete canonical lock resolution after the exact managed Cargo graph check.'''
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys


def require_stage_bases(stage):
    '''📚 Refuse the full lock operation if any guarded shared source changed.'''
    meta = json.loads((stage / "stage.json").read_text())
    for name, expected in meta["bases"].items():
        path = Path(name)
        actual = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
        if actual != expected:
            raise ValueError(f"Canonical PDF stage has a stale preimage: {path}")


def require_unchanged_long_locks(ticket, stage, overlay, repo, env):
    '''📏 Resolve any affected long lock in the managed short overlay before stage publication.'''
    result = subprocess.run(
        (str(repo), "tools", "exec", "--light", "bun", "--",
         str(ticket / "preflight-canonical-pdf-lock-paths.ts"), str(overlay), str(stage)),
        env=env, stdout=subprocess.PIPE, text=True, check=True,
    )
    marker = "PDF_LOCK_PATH_PREFLIGHT "
    records = [line[len(marker):] for line in result.stdout.splitlines() if line.startswith(marker)]
    if len(records) != 1:
        raise ValueError("Missing or repeated canonical lock path preflight output")
    workspaces = json.loads(records[0])
    if not isinstance(workspaces, list) or not all(isinstance(item, str) for item in workspaces):
        raise ValueError("Invalid canonical lock path preflight output")
    for directory in workspaces:
        path = Path(directory) / "Cargo.lock"
        short_lock = overlay / path
        if not short_lock.resolve().is_relative_to(overlay):
            raise ValueError(f"Cargo lock escapes its managed overlay: {path}")
        if (stage / "tree" / path).exists() or not path.is_file():
            raise ValueError(f"An affected lock needs an out-of-budget staged path: {path}")
        before = path.read_bytes()
        manifest = path.with_name("Cargo.toml")
        subprocess.run(
            (str(repo), "stage", "cargo", str(stage), "--store=shared", "--configuration=prototype", "--",
             "update", "--workspace", "--offline", "--manifest-path", manifest.as_posix()),
            check=True, env=env,
        )
        if path.read_bytes() != before or short_lock.read_bytes() != before:
            raise ValueError(f"Full lock resolution changes an out-of-budget staged path: {path}")
        print(f"Over-budget projected path has no lock change: {path}", flush=True)


def run(ticket, stage, lock_run, installation):
    '''🧾 Resolve the complete affected Cargo closure without landing the stage.'''
    stage = stage.resolve(strict=True)
    gates = runpy.run_path(str(ticket / "verify-pdf-carve-after-lock.py"))
    gates["wait_for_lock"](lock_run, 3000)
    focused_log = Path(".cache/f/runs") / lock_run / "output.log"
    focused_lines = focused_log.read_text().splitlines()
    if not any(line.startswith("Verified 4 Wasm PDF roots ") for line in focused_lines):
        raise ValueError("The four-root canonical graph check is missing")
    require_stage_bases(stage)
    protocol = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧬️schema/🔣️.json")
    run_variables = json.loads(protocol.read_text())["definitions"]["Cargo"]["const"]["runVariables"]
    generation = json.loads((installation / "current.json").read_text())["generation"]
    repo = installation / "g" / generation / ("repo.exe" if os.name == "nt" else "repo")
    env = {key: value for key, value in os.environ.items() if key not in run_variables}
    env.update(SEMIO_REPO_BINARY=str(repo), PATH=str(repo.parent) + os.pathsep + os.environ["PATH"])
    overlay_marker = runpy.run_path(str(ticket / "resolve-pdf-carve-locks.py"))["OVERLAY"]
    overlays = {Path(match[1]).resolve(strict=True) for line in focused_lines if (match := overlay_marker.fullmatch(line))}
    if len(overlays) != 1:
        raise ValueError("The focused locks did not share one managed overlay")
    (overlay,) = overlays
    require_unchanged_long_locks(ticket, stage, overlay, repo, env)
    require_stage_bases(stage)
    subprocess.run((str(repo), "stage", "lock", str(stage)), check=True, env=env)
    require_stage_bases(stage)


if __name__ == "__main__":
    run(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], Path(sys.argv[4]))
