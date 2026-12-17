from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
compiler = Path(sys.argv[2])
source = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🧰️js-runtime/🦀️.rs"
output = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/js-runtime-test"
output.parent.mkdir(parents=True, exist_ok=True)
subprocess.run([str(compiler), "--edition", "2021", "--test", "--crate-name", "semio_js_runtime_test", str(source), "-o", str(output)], cwd=root, check=True)
subprocess.run([str(output)], cwd=root, check=True)
output.unlink()
