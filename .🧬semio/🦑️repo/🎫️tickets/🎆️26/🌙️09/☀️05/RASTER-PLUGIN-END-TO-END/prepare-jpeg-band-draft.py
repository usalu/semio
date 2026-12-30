"""🧪️ Prepare the historical native JPEG draft as short-lived, ticket-local input."""
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
out = ticket / "🗑️generated" / "jpeg-band-draft"
out.mkdir(parents=True, exist_ok=True)
root = Path("🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode")
files = {"🎟️entropy.rs": "entropy.rs", "🏃️batch/🦀️.rs": "batch.rs", "📐️idct/🦀️.rs": "idct.rs", "🦀️.rs": "decoder.rs"}
for original, flat in files.items():
    (out / flat).write_bytes((root / original).read_bytes())
patch = (ticket / "jpeg-row-streaming-on-0533.patch").read_text()
for original, flat in files.items():
    path = (root / original).as_posix()
    patch = patch.replace("--- a/" + path, "--- " + flat).replace("+++ b/" + path, "+++ " + flat)
process = subprocess.run(["patch", "--batch", "--fuzz=0", "-p0"], cwd=out, input=patch, text=True, capture_output=True)
print(process.stdout)
if process.returncode:
    raise SystemExit(process.stderr)
