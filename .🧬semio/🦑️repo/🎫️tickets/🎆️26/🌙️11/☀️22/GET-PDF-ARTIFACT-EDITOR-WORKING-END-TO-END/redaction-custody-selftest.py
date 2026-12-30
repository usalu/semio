from pathlib import Path
import sys
import subprocess
from pypdf import PdfWriter
from pypdf.generic import DecodedStreamObject

root = Path(sys.argv[1])
oracle = root / "redaction-custody-oracle.py"
generated = root / "🗑️generated"
source = generated / "fixtures/wave3/pages.pdf"
clean = generated / "r3-rm/en-redacted.pdf"
dirty = generated / "redact-orphan.pdf"
writer = PdfWriter(clone_from=clean)
orphan = DecodedStreamObject()
orphan.set_data(b"BT <5061676520626f64792031> Tj ET")
writer._add_object(orphan.flate_encode())
writer.write(dirty)
for candidate, code in ((clean, 0), (dirty, 1)):
    result = subprocess.run([sys.executable, "-B", str(oracle), str(source), str(candidate), "Page body 1"], capture_output=True, text=True, check=False)
    assert result.returncode == code, (candidate, result.returncode, result.stderr)
    print(result.stdout.strip())
