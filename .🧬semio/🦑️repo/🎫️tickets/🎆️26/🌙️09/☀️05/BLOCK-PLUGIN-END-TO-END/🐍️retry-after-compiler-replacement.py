"""🏗️ Admit the release compiler image under its lease-aware storage quote."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import time

TICKET = Path(__file__).parent
ENVIRONMENT = {**os.environ, "SEMIO_OFFLOAD": "never", "SEMIO_UNIT_CACHE_REMOTE": "off"}


def emit(line):
    """📝 Publish compiler admission progress."""
    print(line, flush=True)


def compiler_geometry():
    """📏 Read the active compiler image and funded geometry from the repository owner."""
    quote = subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--",
         str(TICKET / "🗑️generated" / "compiler-storage-quote.ts")],
        text=True, capture_output=True,
    )
    if quote.returncode:
        lines = (quote.stderr or quote.stdout).splitlines()
        diagnostic = " | ".join(line[:1000] for line in lines[-8:] if line.strip())
        raise RuntimeError(f"Compiler storage quote exited with status {quote.returncode}: {diagnostic}")
    geometry, = (json.loads(row) for row in quote.stdout.splitlines() if row.startswith('{"actual":'))
    return geometry


def compiler_image_holders(image):
    """🔎 Read the current shared leases for the measured compiler image."""
    snapshot = subprocess.run(["repo", "leases", "status", "--json"], check=True, text=True, capture_output=True)
    return {lease["pid"] for lease in json.loads(snapshot.stdout)["holders"]
            if lease["mode"] == "shared" and lease["resource"] == image}


def replace_compiler():
    """🛠️ Let repo replace the image if ready, and stop only this setup on a reported busy result."""
    with subprocess.Popen(
        ["repo", "tools", "setup", "all"], env={**ENVIRONMENT, "SEMIO_COMPILER_CHILD_REBIRTH": "waiting"},
        text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    ) as replacement:
        for line in replacement.stdout:
            clean = line.rstrip()
            emit(clean if len(clean) <= 1400 else clean[:1400] + " …")
            if not (clean.startswith("The compiler child ") and "stays at" in clean and "still held" in clean):
                continue
            if replacement.poll() is None:
                replacement.terminate()
            try:
                replacement.wait(timeout=20)
            except subprocess.TimeoutExpired:
                replacement.kill()
                replacement.wait()
            return False
        status = replacement.wait()
        if status:
            raise RuntimeError(f"Compiler child replacement exited with status {status}")
        return True


def await_compiler(deadline):
    """🔁 Queue behind shared holders before new work enters the exact compiler image lane."""
    geometry = compiler_geometry()
    while geometry["actual"] < geometry["quote"]["filesystemBytes"]:
        if time.monotonic() >= deadline:
            raise TimeoutError(f"Compiler child replacement is not ready: {geometry}")
        holders = sorted(compiler_image_holders(geometry["imageLease"]))
        emit(f"Requesting lease-aware compiler replacement behind shared holders {holders}")
        settled = replace_compiler()
        geometry = compiler_geometry()
        if settled and geometry["actual"] < geometry["quote"]["filesystemBytes"]:
            raise RuntimeError(f"Compiler child replacement is not ready: {geometry}")
    return geometry


def main():
    """🎛️ Verify the replacement has been mounted and report its funded geometry."""
    cli = argparse.ArgumentParser(description=__doc__)
    setup_input = cli.add_mutually_exclusive_group(required=True)
    setup_input.add_argument("--setup-run")
    setup_input.add_argument("--retry-storage", action="store_true")
    args = cli.parse_args()
    if args.setup_run:
        verify = runpy.run_path(str(TICKET / "🐍️verify-next-block-release.py"))
        handoff = runpy.run_path(str(TICKET / "🐍️verify-release-puzzle-handoffs.py"))
        setup = handoff["run_receipt"](args.setup_run)
        emit(f"Waiting for managed run {args.setup_run}")
        try:
            verify["wait_for_builds"]([setup], 1800)
        except RuntimeError as error:
            emit(str(error))
    geometry = await_compiler(time.monotonic() + 7200)
    emit(json.dumps({"compilerStorage": geometry}))


if __name__ == "__main__":
    main()
