from pathlib import Path
import shutil
import subprocess
root=Path(__file__).parent
out=root/"🗑️generated"/"native-paste-fault-close"
source=out/"fault-close-fixture.rs"
source.write_text((root/"native-paste-fault-close-fixture.inc").read_text())
rustc=shutil.which("rustc") or str(Path.home()/".cargo/bin/rustc")
binary=out/"fault-close-fixture"
subprocess.run([rustc,"--edition=2024","--test",str(source),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
