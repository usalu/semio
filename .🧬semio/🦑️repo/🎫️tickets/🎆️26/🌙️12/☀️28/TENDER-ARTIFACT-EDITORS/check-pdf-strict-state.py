from pathlib import Path
import subprocess
root = Path.cwd()
base = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🔤️text-string'
table = next(line for line in (base / '🦀️.rs').read_text().splitlines() if line.startswith('pub const PDF_DOC_ENCODING:'))
output = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated/pdf-strict-state-test'
wrapper = table + '\n#[path = "' + str(base / '🔏️strict.rs') + '"] mod strict;\n'
subprocess.run(['rustc', '--edition=2021', '--test', '--crate-name', 'pdf_strict_state', '-', '-o', str(output)], input=wrapper, text=True, check=True)
try:
    subprocess.run([str(output)], check=True)
finally:
    output.unlink(missing_ok=True)
