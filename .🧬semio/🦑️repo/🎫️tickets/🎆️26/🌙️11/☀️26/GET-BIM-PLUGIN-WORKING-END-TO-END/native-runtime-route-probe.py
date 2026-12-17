import os
import subprocess
import sys
from pathlib import Path

owner = Path(sys.argv[1])
toolchain = Path(sys.argv[3])
suffix = ".exe" if os.name == "nt" else ""
output = Path(sys.argv[2]) / ("runtime-route.exe" if os.name == "nt" else "runtime-route")
source = (owner / "🦀️.rs").read_text(encoding="utf-8")
tests = (owner / "🧪️tests" / "🦀️.rs").read_text(encoding="utf-8")
start = source.index("fn runtime_resolved_path(")
end = source.index("pub(super) fn runtime_executable(", start)
test_start = tests.index('#[cfg(unix)]\n#[test]\nfn runtime_custody_resolves_aliases_before_partition_comparison')
test_end = tests.index("\n}", test_start) + len("\n}")
for path in (owner / "🦀️.rs", owner / "📥️adoption" / "🦀️.rs"):
    subprocess.run([str(toolchain / ("rustfmt" + suffix)), "--edition", "2024", "--emit", "stdout", str(path)], stdout=subprocess.DEVNULL, check=True)
with subprocess.Popen(
    [str(toolchain / ("rustc" + suffix)), "--edition=2024", "--test", "--crate-name", "runtime_route", "-o", str(output), "-"],
    stdin=subprocess.PIPE,
    text=True,
    encoding="utf-8",
) as compiler:
    compiler.communicate("use std::path::{Path, PathBuf};\n" + source[start:end] + tests[test_start:test_end])
    if compiler.returncode:
        raise SystemExit(compiler.returncode)
subprocess.run([str(output)], check=True)
