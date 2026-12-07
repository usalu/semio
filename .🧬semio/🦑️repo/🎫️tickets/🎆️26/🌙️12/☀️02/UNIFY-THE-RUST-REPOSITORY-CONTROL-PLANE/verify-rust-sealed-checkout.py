"""🦀 Compare public Rust tool verification on a held repository checkout."""
import argparse
import contextlib
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time


def run(binary, checkout, cwd, language, ids, capacity_directory, machine_state):
    argv = [str(binary), f"--lang={language}", "tools", "verify", *ids]
    environment = {
        **os.environ,
        "SEMIO_WORKSPACE_ROOT": str(checkout),
        "SEMIO_REPO_PROFILE": "1",
        "SEMIO_MACHINE_STATE_DIRECTORY": os.path.abspath(machine_state),
    }
    if capacity_directory is not None:
        environment["SEMIO_HOST_CAPACITY_DIRECTORY"] = str(capacity_directory.resolve())
    started = time.monotonic()
    child = subprocess.run(argv, capture_output=True, cwd=cwd, env=environment, timeout=120)
    return {
        "binarySha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "checkout": str(checkout),
        "capacityDirectory": environment.get("SEMIO_HOST_CAPACITY_DIRECTORY"),
        "cwd": str(cwd),
        "elapsedMilliseconds": round((time.monotonic() - started) * 1000, 1),
        "argv": argv[1:],
        "exit": child.returncode,
        "stdout": child.stdout.decode("utf-8"),
        "stderr": child.stderr.decode("utf-8"),
    }


@contextlib.contextmanager
def history_alias(ticket, state):
    state = state.resolve()
    generated = (ticket / "🗑️generated").resolve()
    assert state.is_relative_to(generated)
    state.mkdir(parents=True, exist_ok=True)
    alias = ticket / f"m{os.getpid():05x}"
    assert len(str(alias).encode("utf-16-le")) // 2 <= 120
    alias.symlink_to(state, target_is_directory=True)
    try:
        yield alias
    finally:
        alias.unlink()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("seal")
    parser.add_argument("--capacity-directory", type=Path)
    parser.add_argument("--machine-state", type=Path, required=True)
    args = parser.parse_args()
    baseline, candidate, checkout = map(Path.resolve, (args.baseline, args.candidate, args.checkout))
    receipt = json.loads((checkout / ".snapshot.json").read_text())
    assert receipt["digest"] == args.seal, receipt
    live = Path(receipt["origin"])
    run_root = checkout / ".cache/f/runs"
    old_records = set(run_root.glob("*/run.json"))
    with history_alias(Path(__file__).absolute().parent, args.machine_state) as history:
        for language, cwd in (("en", live), ("de", checkout)):
            before = run(baseline, checkout, cwd, language, ["rust"], args.capacity_directory, history)
            print(json.dumps(before, ensure_ascii=False), flush=True)
            assert before["exit"] == 2 and "Repository runtime registry handoff refused" in before["stderr"], before
            after = run(candidate, checkout, cwd, language, ["rust"], args.capacity_directory, history)
            print(json.dumps(after, ensure_ascii=False), flush=True)
            assert after["exit"] == 0 and "nightly-2026-07-20" in after["stdout"], after
            assert "tools.verify.native-version.served" in after["stderr"], after
            assert "tools.verify.native-version.probe" in after["stderr"], after
            assert "door.runtime" not in after["stderr"] and "source.capture" not in after["stderr"], after
        mixed = run(candidate, checkout, checkout, "en", ["rust", "bun"], args.capacity_directory, history)
        print(json.dumps(mixed, ensure_ascii=False), flush=True)
        assert mixed["exit"] == 2 and "Repository runtime registry handoff refused" in mixed["stderr"], mixed
        assert "tools.verify.native-version.probe" not in mixed["stderr"], mixed
    assert set(run_root.glob("*/run.json")) == old_records
    assert any(args.machine_state.rglob("run.json"))


if __name__ == "__main__":
    main()
