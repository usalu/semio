from pathlib import Path
import subprocess

root = Path(__file__).parent
binary = root / "🗑️generated" / "group-drag-harness"
binary.parent.mkdir(exist_ok=True)
try:
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", str(root / "group-drag-harness.rs"), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    binary.unlink(missing_ok=True)
