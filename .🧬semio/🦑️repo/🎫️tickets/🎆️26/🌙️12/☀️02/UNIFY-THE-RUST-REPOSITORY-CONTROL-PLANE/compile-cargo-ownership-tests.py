"""🔨️ Compile the focused workspace and actual planner probes from pinned artifacts."""

import subprocess
import sys
from pathlib import Path

compiler, mode, *arguments = sys.argv[1:]
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
target = generated / ("optimized/release" if mode == "optimized-plan" else "entry/debug")
libraries = target / "deps"
executable = generated / f"native-cargo-workspace-{mode}-unit"
if mode in {"plan", "optimized-plan"}:
    dependencies = ["--extern", f"semio_framework_repo_test_file_plan={target}/libsemio_framework_repo_test_file_plan.rlib"]
elif mode == "evidence":
    dependencies = []
    for name in ("serde", "serde_json", "semio_framework_toml_syntax", "semio_framework_rust_syntax", "semio_framework_repo_workspace", "semio_framework_filesystem_workspace"):
        artifact = max(libraries.glob(f"lib{name}-*.rlib"), key=lambda path: path.stat().st_mtime)
        dependencies.extend(["--extern", f"{name}={artifact}"])
else:
    raise SystemExit("Unknown probe mode")
source = ticket / f"verify-cargo-workspace-{'evidence' if mode=='evidence' else 'native'}.rs"
subprocess.run([compiler, "--test", "--edition=2021", "-Cdebuginfo=0", "-L", f"dependency={libraries}", *dependencies, source, "-o", executable], check=True)
if arguments:
    raise SystemExit(subprocess.run([str(executable), str(Path.cwd()), *arguments]).returncode)
