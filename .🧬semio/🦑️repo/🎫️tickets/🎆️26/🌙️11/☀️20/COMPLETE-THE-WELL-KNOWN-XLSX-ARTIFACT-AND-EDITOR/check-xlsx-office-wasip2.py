import os
from pathlib import Path
import subprocess


def main():
    """🧩️ Type-checks the current Office components on the Wasip2 target."""
    ticket = Path(__file__).resolve().parent
    workspace = next(p for p in ticket.parents if (p / "🌎️hub/Cargo.toml").is_file())
    generated = ticket / "🗑️generated"
    env = os.environ | {
        "CARGO_TARGET_DIR": str(generated / "w" / "t"),
        "CARGO_BUILD_BUILD_DIR": str(generated / "w" / "b"),
        "CARGO_BUILD_JOBS": "1",
        "CARGO_INCREMENTAL": "0",
        "RUSTC": "rustc",
        "RUSTC_WRAPPER": "",
    }
    log = generated / "office-wasip2-check.log"
    with log.open("w") as stream:
        status = subprocess.run(
            ["cargo", "check", "--locked", "--offline", "--target", "wasm32-wasip2",
             "--manifest-path", str(workspace / "🌎️hub/Cargo.toml"),
             "-p", "semio-hub-stdio-office-component", "-p", "semio-hub-stdio-office-xlsx-prototype-component"],
            cwd=workspace, env=env, stdout=stream, stderr=subprocess.STDOUT,
        ).returncode
    lines = log.read_text().splitlines()
    print("Office Wasip2", status, *[line for line in lines if line.startswith(("error", "    Finished"))][-12:], sep="\n", flush=True)
    return status


if __name__ == "__main__":
    raise SystemExit(main())
