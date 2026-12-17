from pathlib import Path
import shutil
import subprocess

root = Path(__file__).parent
out = root / "🗑️generated" / "native-settlement"
fixture = out / "context-fixture.rs"
fixture.write_text((root / "native-settlement-context-fixture.inc").read_text())
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
binary = out / "context-fixture"
subprocess.run([rustc, "--edition=2024", "--test", str(fixture), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
