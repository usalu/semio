from pathlib import Path
import subprocess
root = Path.cwd()
source = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🗃️name-index.rs'
output = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated/pdf-name-index-test'
subprocess.run(['rustc', '--crate-name', 'pdf_name_index', '--edition=2021', '--test', str(source), '-o', str(output)], check=True)
try:
    subprocess.run([str(output)], check=True)
finally:
    output.unlink(missing_ok=True)
