import os
from pathlib import Path
import subprocess
import sys


def main():
    """🌐️ Type-checks the portable XLSX mutation crate for the installed native targets."""
    ticket = Path(__file__).resolve().parent
    workspace = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
    generated = ticket / "🗑️generated"
    manifest = workspace / sys.argv[1] / "🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml"
    env = os.environ | {
        "CARGO_TARGET_DIR": str(generated / "target-check"),
        "CARGO_BUILD_JOBS": "1",
        "CARGO_INCREMENTAL": "0",
        "RUSTC": "rustc",
        "RUSTC_WRAPPER": "",
    }
    failed = False
    for target in sys.argv[2:]:
        log = generated / f"native-target-{target}.log"
        with log.open("w") as stream:
            status = subprocess.run(
                ["cargo", "check", "--locked", "--offline", "--target", target, "--manifest-path", str(manifest)],
                cwd=workspace, env=env, stdout=stream, stderr=subprocess.STDOUT,
            ).returncode
        lines = log.read_text().splitlines()
        print(target, status, *[line for line in lines if line.startswith(("error", "    Finished"))][-8:], sep="\n", flush=True)
        failed |= status != 0
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
