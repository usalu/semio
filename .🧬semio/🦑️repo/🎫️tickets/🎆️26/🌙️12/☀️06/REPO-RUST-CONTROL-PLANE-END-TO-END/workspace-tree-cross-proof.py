"""Type-check the exact physical tree publisher against the installed target standard libraries."""
from pathlib import Path
import subprocess
import sys
import tempfile

compiler = Path(sys.argv[1]).resolve(strict=True)
framework = Path("🧰️framework/🔨️modules")
digest = framework / "🔏️hash/📦️packages/🦀️rust/🦀️.rs"
workspace = framework / "📁️filesystem/📝️workspace/🦀️.rs"
staging = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(dir=staging, prefix="tree-target-") as directory:
    for target in sys.argv[2:]:
        root = Path(directory) / target
        root.mkdir()
        common = [compiler, "--edition=2021", "--crate-type=rlib", "--emit=metadata", "--target", target]
        dependency = root / "libsemio_framework_hash.rmeta"
        output = root / "libsemio_framework_filesystem_workspace.rmeta"
        subprocess.run([*common, "--crate-name", "semio_framework_hash", digest, "-o", dependency], check=True)
        subprocess.run([*common, "--crate-name", "semio_framework_filesystem_workspace", workspace,
                        "--extern", f"semio_framework_hash={dependency}", "-o", output], check=True)
        assert output.stat().st_size > 0
        print(f"Physical tree publisher type-checked for {target}", flush=True)
