from pathlib import Path
import shutil
import subprocess

root = Path(__file__).parent
out = root / "🗑️generated" / "ingress-payload-close"
source = out / "argument-retirement-test.rs"
source.write_text((root / "native-argument-retirement-fixture.inc").read_text())
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = out / "argument-retirement-test"
subprocess.run([rustc, "--edition=2024", "--test", str(source), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
