"""Run the Source-window publication law using the existing native test cache."""
from pathlib import Path
import os
import subprocess
import sys

target = Path(__file__).resolve().parent / "🗑️generated" / "cargo"
env = os.environ | {"RUSTC": "rustc", "RUSTC_WRAPPER": "", "CARGO_BUILD_JOBS": "1", "CARGO_INCREMENTAL": "0", "CARGO_TARGET_DIR": str(target)}
raise SystemExit(subprocess.run(["cargo", "test", "--offline", "--manifest-path", '✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/📦️packages/🦀️rust/Cargo.toml', "--lib", *sys.argv[1:]], env=env).returncode)
