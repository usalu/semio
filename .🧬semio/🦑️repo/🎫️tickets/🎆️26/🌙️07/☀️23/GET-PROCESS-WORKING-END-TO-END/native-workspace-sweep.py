#!/usr/bin/env python3
"""🧪 Run or resume the staged Process3D native workspace acceptance sweep."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib

TICKET = Path(__file__).resolve().parent
ROOT = next(parent for parent in TICKET.parents if (parent / "rust-toolchain.toml").exists())
WORKSPACE = ROOT / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d"
GENERATED = TICKET / "🗑️generated"


def inventory(workspace):
    manifest = tomllib.loads((workspace / "Cargo.toml").read_text())
    stages = [("lib:workspace", ["--workspace", "--lib"]), ("doc:workspace", ["--workspace", "--doc"])]
    targets = set()
    libraries = doctests = 0
    for member in manifest["workspace"]["members"]:
        crate = tomllib.loads((workspace / member / "Cargo.toml").read_text())
        name = crate["package"]["name"]
        lib = crate.get("lib", {})
        if lib.get("test", True):
            libraries += 1
        if lib.get("doctest", True):
            doctests += 1
        for target in crate.get("test", []):
            name = target["name"]
            if name in targets:
                raise ValueError(f"duplicate integration target: {name}")
            targets.add(name)
            stages.append((f"test:{name}", ["--workspace", "--test", name]))
    if libraries != 22 or doctests != 22 or len(targets) != 25:
        raise ValueError("workspace inventory differs from the audited 22 libraries, 22 doctests, and 25 integration tests")
    return stages


def save(path, state):
    path.parent.mkdir(parents=True, exist_ok=True)
    temp = path.with_suffix(".tmp")
    temp.write_text(json.dumps(state, indent=2) + "\n")
    temp.replace(path)


def command(stage, memory, cpu):
    cargo = [str(TICKET / "hub-cargo.sh")]
    if os.name == "nt" or not shutil.which("zsh"):
        cargo = [str(Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "bin" / ("cargo.exe" if os.name == "nt" else "cargo"))]
    return ["repo", "capacity", "run", f"--memory={memory}", f"--cpu={cpu}", "--", *cargo, "test", "--no-fail-fast", *stage]


def run(stages, state, state_path, retry_memory, memory, cpu):
    for index, (name, selection) in enumerate(stages):
        entry = state["stages"][name]
        if retry_memory and entry["status"] != "memory-cancelled":
            continue
        if not retry_memory and entry["status"] != "pending":
            continue
        attempts = entry.setdefault("attempts", [])
        number = len(attempts) + 1
        log = state_path.parent / f"stage-{index:02}-attempt-{number:02}.log"
        while log.exists():
            number += 1
            log = state_path.parent / f"stage-{index:02}-attempt-{number:02}.log"
        attempt = {"status": "running", "exit": None, "log": str(log)}
        attempts.append(attempt)
        entry.pop("evidence", None)
        entry.pop("error", None)
        entry.update(attempt)
        save(state_path, state)
        env = os.environ | {
            "CARGO_BUILD_RUSTC": "rustc",
            "CARGO_BUILD_JOBS": str(cpu),
            "CARGO_TARGET_DIR": str(GENERATED / "native-tests/target"),
            "CARGO_BUILD_BUILD_DIR": str(GENERATED / "native-tests/build"),
            "CARGO_PROFILE_DEV_DEBUG": "0",
            "CARGO_INCREMENTAL": "0",
            "CARGO_PROFILE_DEV_SPLIT_DEBUGINFO": "off",
            "RUST_MIN_STACK": "67108864",
            "RUST_TEST_THREADS": "1",
            "SEMIO_LANGUAGE": "en",
        }
        env.pop("SEMIO_HOST_CAPACITY", None)
        if os.name != "nt" and shutil.which("zsh"):
            env["CARGO_BUILD_RUSTC_WRAPPER"] = str(TICKET / "native-acceptance-rustc.sh")
        else:
            env.pop("CARGO_BUILD_RUSTC_WRAPPER", None)
        try:
            with log.open("w") as output:
                result = subprocess.run(command(selection, memory, cpu), cwd=WORKSPACE, env=env, stdout=output, stderr=subprocess.STDOUT)
            attempt.update(status="passed" if result.returncode == 0 else "failed", exit=result.returncode)
            entry.update(attempt)
        except (OSError, KeyboardInterrupt) as error:
            attempt.update(status="interrupted", exit=None, error=str(error))
            entry.update(attempt)
            save(state_path, state)
            raise
        save(state_path, state)
    return all(entry["status"] == "passed" for entry in state["stages"].values())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["plan", "run", "retry-memory", "mark-memory", "status"])
    parser.add_argument("--stage")
    parser.add_argument("--evidence", type=Path)
    parser.add_argument("--state", type=Path, default=GENERATED / "native-workspace-sweep/state.json")
    parser.add_argument("--memory", type=int, default=4096)
    parser.add_argument("--cpu", type=int, default=1)
    args = parser.parse_args()
    stages = inventory(WORKSPACE)
    if args.action == "plan":
        for name, selection in stages:
            print(name, " ".join(selection))
        return 0
    state = json.loads(args.state.read_text()) if args.state.exists() else {"stages": {name: {"status": "pending", "exit": None} for name, _ in stages}}
    if list(state["stages"]) != [name for name, _ in stages]:
        parser.error("recorded stage inventory differs from the live workspace")
    if args.action == "mark-memory":
        if args.stage not in state["stages"] or not args.evidence or not args.evidence.is_file():
            parser.error("mark-memory requires a recorded stage and evidence file")
        entry = state["stages"][args.stage]
        if entry["status"] not in ("failed", "interrupted"):
            parser.error("only a failed or interrupted stage can be marked memory-cancelled")
        evidence = args.evidence.read_text().lower()
        if "memory" not in evidence or not any(word in evidence for word in ("cancel", "kill", "pressure")):
            parser.error("evidence must describe memory cancellation")
        entry.update(status="memory-cancelled", evidence=str(args.evidence.resolve()))
        if entry.get("attempts"):
            entry["attempts"][-1].update(status="memory-cancelled", evidence=str(args.evidence.resolve()))
        save(args.state, state)
    elif args.action in ("run", "retry-memory"):
        return 0 if run(stages, state, args.state, args.action == "retry-memory", args.memory, args.cpu) else 1
    else:
        print(json.dumps(state, indent=2))
        return 0 if all(entry["status"] == "passed" for entry in state["stages"].values()) else 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
