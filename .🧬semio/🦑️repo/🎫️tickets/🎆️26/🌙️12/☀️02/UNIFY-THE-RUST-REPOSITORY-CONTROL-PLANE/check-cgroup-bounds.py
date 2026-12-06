"""🧪 Execute the portable Linux memory bounds fixture on the development host."""
from pathlib import Path
import os
import subprocess
import sys
t=Path(__file__).resolve().parent
generated=t/"🗑️generated"
b=next(Path("🧰️framework").glob("*/🏃️process/*/🌡️host-capacity"))
src=(b/"📡️sampling/🐧️linux/🧱️memory/🦀️.rs").absolute()
main=generated/"cgroup-memory-check.rs"
main.write_text(f'#[path="{src}"] mod memory;\n')
deps=generated/"entry/debug/deps"
serde=next(deps.glob("libserde_json-*.rlib"))
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
binary=generated/"cgroup-memory-test"
subprocess.run([rustc,"--edition=2021","--test",main,"--extern",f"serde_json={serde}","-L",f"dependency={deps}","-o",binary],check=True)
subprocess.run([binary],check=True)
