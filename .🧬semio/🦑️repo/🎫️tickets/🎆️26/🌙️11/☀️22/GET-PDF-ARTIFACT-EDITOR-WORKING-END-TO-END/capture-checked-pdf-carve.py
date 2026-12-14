'''🏗️ Hand an exact checked carve to the native Source tests and Wasm capture.'''
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

RUN_ID = re.compile(r"^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+):")


def run(ticket, stage, check_run, capture_name):
    '''🔗 Require the checked stage and its own native tests before starting capture.'''
    gates = runpy.run_path(str(ticket / "verify-pdf-carve-after-lock.py"))
    capture = runpy.run_path(str(ticket / "pdf-capture-after-native.py"))
    gates["wait_for_lock"](check_run)
    stage = stage.resolve(strict=True)
    identity = capture["stage_identity"](stage)
    commands = (
        "repo", "stage", "cargo", str(stage), "--store=shared", "--configuration=prototype", "--",
        "test", "--manifest-path", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml",
        "-p", "semio-s-artifact-stdio-pdf-schema-5", "--locked", "--lib", "--jobs", "1", "pdf_source_",
    )
    protocol = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧬️schema/🔣️.json")
    run_variables = json.loads(protocol.read_text())["definitions"]["Cargo"]["const"]["runVariables"]
    environment = {key: value for key, value in os.environ.items() if key not in run_variables}
    native_run = None
    with subprocess.Popen(commands, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) as process:
        for line in process.stdout:
            print(line, end="", flush=True)
            match = RUN_ID.match(line)
            if native_run is None and match:
                native_run = match[1]
        if process.wait():
            raise subprocess.CalledProcessError(process.returncode, commands)
    if native_run is None:
        raise ValueError("The exact native test run did not appear in the repository ledger")
    if capture["stage_identity"](stage) != identity:
        raise ValueError("The staged input changed during the native test")
    capture["run"](ticket, stage, native_run, capture_name)


if __name__ == "__main__":
    run(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4])
