#!/usr/bin/env python3
"""🧭 Run the existing Norm mutation checks and WASI builds serially."""

from pathlib import Path
import subprocess
import sys


artifacts = Path.cwd() / "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
output = Path(__file__).parent / "🗑️generated/grouped-dispatch"
output.mkdir(parents=True, exist_ok=True)
cargo = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--"]
commands = {
    "native-laws": ["test", "--lib", "--test", "mutation_vectors", "--no-fail-fast"],
    "native-vectors": ["test", "--test", "mutation_vectors"],
    "wasip2-lib": ["build", "--lib", "--target", "wasm32-wasip2"],
}

for request in sys.argv[1:]:
    family, _, target = request.partition(":")
    workspace, = artifacts.glob(f"*{family}")
    package = f"semio-s-artifact-norm-{family}-mutations"
    for kind in (target,) if target else ("native-laws", "wasip2-lib"):
        stem = output / f"{family}-grouped-{kind}"
        with stem.with_suffix(".log").open("w") as log:
            completed = subprocess.run([*cargo, *commands[kind], "--offline", "--locked", "-p", package], cwd=workspace, stdout=log, stderr=subprocess.STDOUT)
        stem.with_suffix(".rc").write_text(f"{completed.returncode}\n")
        print(f"{family} {kind} exited {completed.returncode}", flush=True)
        if completed.returncode:
            sys.exit(completed.returncode)
