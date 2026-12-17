from pathlib import Path
import shutil
import subprocess
t=Path(__file__).resolve().parent
o=t/"🗑️generated"/"paste-ingress-recovery"
f=o/"fixture.rs"
f.write_text((t/"native-ingress-orphan-fixture.inc").read_text())
r=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
subprocess.run([r,"--edition=2024","--test",str(f),"-o",str(o/"fixture")],check=True)
subprocess.run([str(o/"fixture")],check=True)
