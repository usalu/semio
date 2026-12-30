"""📦️ Captures a linked browser component and emits its descriptor and actor."""
import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess


def capture(raw, out, emitter, previous):
    """🧾️ Require a fresh component and prepare publishing inputs."""
    out.mkdir(parents=True, exist_ok=True)
    release = out / "component.wasm"
    with raw.open("rb") as source:
        if source.read(8) != bytes.fromhex("0061736d0d000100"):
            raise ValueError(f"{raw} is not a WebAssembly component")
        source.seek(0)
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    if digest == previous:
        raise ValueError("The relink did not produce a new component")
    shutil.copyfile(raw, release)
    with release.open("rb") as target:
        if hashlib.file_digest(target, "sha256").hexdigest() != digest:
            raise RuntimeError("The component changed while it was copied")
    print(f"Component {digest} ({release.stat().st_size} bytes)", flush=True)
    receipt = out / "describe.log"
    command = [str(emitter.resolve()), "describe", str(release.resolve()), "--out", str((out / "describe").resolve()), "--prepare-actor"]
    with receipt.open("wb") as stream:
        result = subprocess.run(command, stdout=stream, stderr=subprocess.STDOUT, check=False)
    if result.returncode:
        print(receipt.read_text(errors="replace")[-5000:], flush=True)
    result.check_returncode()
    print(f"Descriptor and actor prepared in {out / 'describe'}", flush=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("component", type=Path)
    cli.add_argument("candidate", type=Path)
    cli.add_argument("emitter", type=Path)
    cli.add_argument("previous_sha256")
    options = cli.parse_args()
    capture(options.component, options.candidate, options.emitter, options.previous_sha256)
