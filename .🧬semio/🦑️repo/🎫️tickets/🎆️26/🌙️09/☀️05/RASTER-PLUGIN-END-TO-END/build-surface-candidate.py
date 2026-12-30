"""🎨️ Links the Raster surface engine from a locked, local compiler snapshot."""
import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess


def build(candidate, snapshot, lane, compiler):
    """🔧️ Compile the browser target and preserve the linked bytes in the ticket."""
    if not re.fullmatch(r"[a-z][a-z0-9-]*", candidate):
        raise ValueError(f"Invalid surface candidate name: {candidate}")
    output = Path(__file__).resolve().parent / "🗑️generated" / candidate
    output.mkdir(parents=True, exist_ok=True)
    target = lane / "engines/t"
    lock = snapshot / "Cargo.lock"
    checksum = hashlib.sha256(lock.read_bytes()).digest()
    manifest = snapshot / "🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust/Cargo.toml"
    command = [
        str(compiler / "cargo"), "build", "-j", "2", "--locked", "--offline",
        "--lib", "--manifest-path", str(manifest), "--profile", "release",
        "--target", "wasm32-unknown-unknown", "--config", str(snapshot / ".cargo/config.toml"),
    ]
    env = {
        **os.environ,
        "PATH": str(compiler) + os.pathsep + os.environ.get("PATH", ""),
        "CARGO_HOME": str(lane / "cargo/home"),
        "RUSTC": str(compiler / "rustc"),
        "RUSTC_WRAPPER": "",
        "CARGO_TARGET_DIR": str(target),
        "CARGO_BUILD_BUILD_DIR": str(lane / "engines/b"),
        "SEMIO_BUILD_MODE": "release",
        "CARGO_TERM_COLOR": "never",
    }
    log = output / "cargo.log"
    with log.open("wb") as stream:
        process = subprocess.Popen(command, cwd=snapshot, env=env, stdout=stream, stderr=subprocess.STDOUT)
        print(f"Linking surface engine in process {process.pid}; log {log}", flush=True)
        status = process.wait()
    print("\n".join(log.read_text(errors="replace").splitlines()[-12:]))
    if hashlib.sha256(lock.read_bytes()).digest() != checksum:
        raise RuntimeError("The frozen workspace lock changed during the engine build")
    if status:
        raise SystemExit(status)
    name = "semio_framework_surface_component.wasm"
    package = output / name
    shutil.copyfile(target / "wasm32-unknown-unknown" / "release" / name, package)
    with package.open("rb") as stream:
        if stream.read(8) != bytes.fromhex("0061736d01000000"):
            raise ValueError("The surface compiler did not produce a core Wasm module")
        stream.seek(0)
        print("Raw surface engine", hashlib.file_digest(stream, "sha256").hexdigest())


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("candidate")
    cli.add_argument("snapshot", type=Path)
    cli.add_argument("lane", type=Path)
    cli.add_argument("compiler", type=Path)
    args = cli.parse_args()
    build(args.candidate, args.snapshot, args.lane, args.compiler)
