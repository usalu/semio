"""🧪️ Runs the retained SPR caller and verifier offline against the same committed frames."""
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
original = (ticket / "retained-spr-body-probe.rs").read_text()
codec = Path("🧰️framework/🔨️modules/📡️replication/⚙️codec/🦀️.rs").read_text()
crc = codec[codec.index("const CRC32C_POLY"):codec.index("//#endregion 🔖️Crc")]
start = original.index("pub struct Crc32cCursor")
end = original.index("#[path", start)
frames = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/📚️frames/🦀️.rs").resolve()
caller = (ticket / "retained-spr-frame-caller-probe.rs").read_text().split("\n", 1)[1]
rust_frames = "#[path = " + json.dumps(str(frames), ensure_ascii=False) + "]\nmod frames;\n"
source = generated / "retained-spr-caller.rs"
source.write_text(original[:start] + crc + original[end:original.index("fn main()")] + rust_frames + caller)
program = generated / "retained-spr-caller"
subprocess.run([sys.argv[1], "--edition=2021", "-Copt-level=2", "-A", "warnings", str(source), "-o", str(program)], check=True)
subprocess.run([str(program.resolve())], check=True)
