"""🦀 Run a ticket-local Cargo fallback against a shared compilation cache."""

import os
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
lane, *arguments = sys.argv[1:]
if lane not in {"registration", "lane-0", "lane-w"} or not arguments:
    sys.exit("usage: check-current-build.py {registration|lane-0|lane-w} <cargo command and arguments>")
target = ticket / "🗑️generated/native-target" / lane
suffix = ".exe" if os.name == "nt" else ""
executable = "cargo" + suffix
cached = sorted((root / ".cache/b/t/m/r").glob(f"*/toolchains/nightly-*/bin/{executable}"), reverse=True)
cargo = cached[0] if cached else Path(shutil.which(executable) or executable)
environment = dict(os.environ, CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0")
environment.setdefault("CARGO_BUILD_JOBS", "2")
environment["PATH"] = str(cargo.parent) + os.pathsep + environment.get("PATH", "")
environment["CARGO_TARGET_DIR"] = str(target / "t")
environment["CARGO_BUILD_BUILD_DIR"] = str(target / "b")
environment["CARGO_BUILD_RUSTC"] = str(cargo.with_name("rustc" + suffix))
environment["RUSTC_WRAPPER"] = ""
command = [cargo, "--config", 'build.rustc-wrapper=""', "--config", 'build.rustflags=["-Z","threads=1"]', *arguments]
sys.exit(subprocess.run(command, cwd=root, env=environment).returncode)
