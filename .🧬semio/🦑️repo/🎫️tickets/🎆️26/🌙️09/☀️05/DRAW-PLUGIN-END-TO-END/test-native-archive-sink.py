from pathlib import Path
import subprocess
p=Path(__file__).parent;rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/native-archive-sink-test"
subprocess.run([rustc,"--edition=2021","--test",str(p/"native-archive-sink-test.rs"),"-o",str(out)],check=True);subprocess.run([str(out.resolve())],check=True)
