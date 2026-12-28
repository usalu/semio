"""🧪️ Verify the mounted BRep native source after the active release and hub compile finish."""

import json
import os
from pathlib import Path
import subprocess
import sys
from time import monotonic, sleep

PREREQUISITES = (
    "20261228T010234344Z-58090-cm6yb0",
    "20261228T014702897Z-91604-glf61a",
)
MANIFEST = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml'


def wait_for_current_builds(prerequisites):
    """⏳ Wait on the exact live repo runs so the native test can reuse the released capacity."""
    deadline = monotonic() + 7200
    pending = set(prerequisites)
    while pending and monotonic() < deadline:
        for receipt in list(pending):
            path = Path(".cache/f/runs") / receipt / "run.json"
            state = json.loads(path.read_bytes())
            if state["state"] == "finished":
                print(f"{receipt} finished with exit code {state['exitCode']}", flush=True)
                pending.remove(receipt)
            elif state["state"] == "running":
                try:
                    os.kill(state["pid"], 0)
                except ProcessLookupError:
                    print(f"{receipt} process is gone", flush=True)
                    pending.remove(receipt)
            else:
                raise RuntimeError(f"Unknown repo run state in {path}")
        if pending:
            sleep(15)
    if pending:
        raise TimeoutError(f"Prerequisite repo runs still active: {sorted(pending)}")


def main():
    """📦️ Run the source-bound decoder, handoff and retirement cases."""
    editor = len(sys.argv) > 1 and sys.argv[1] == "editor"
    prerequisites = (*PREREQUISITES, "20261228T015212537Z-43720-50ceak") if editor else PREREQUISITES
    manifest = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml" if editor else MANIFEST
    test = (
        "picked_brep_preserves_exact_source_and_rejects_stale_or_cancelled_delivery"
        if editor else "original_brep_keeps_its_source_through_admission_decode_and_cancel"
    )
    features = [] if editor else ["--features", "owned-receiving"]
    print(f"Waiting on the exact build receipts before running {test}", flush=True)
    wait_for_current_builds(prerequisites)
    environment = {**os.environ, "SEMIO_OFFLOAD": "never"}
    environment.pop("SEMIO_REPO_SEAL", None)
    subprocess.run([
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
        "--", "test", "--manifest-path", manifest, *features, "--lib", test,
    ], check=True, env=environment)


if __name__ == "__main__":
    main()
