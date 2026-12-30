"""♿ Compare tagged fixture alternatives with independent PDF readers."""
import io
import json
from pathlib import Path
import fitz
from pypdf import PdfReader

root = Path.cwd() / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/♿️accessibility'
fixture = json.loads((root / '🔣️.json').read_text())
original = (root / '📄️tagged.pdf').read_bytes()
needle = b'A red square'
assert original.count(needle) == 1
for case in fixture['textStrings']:
    replacement = bytes.fromhex(case['encodedHex'])
    assert len(replacement) == len(needle)
    data = original.replace(needle, replacement)
    reader = PdfReader(io.BytesIO(data), strict=True)
    figures = reader.trailer['/Root']['/StructTreeRoot']['/K']
    actual = figures[0].get_object()['/Alt']
    assert actual == case['expected'], (case, actual)
    doc = fitz.open(stream=data, filetype='pdf')
    kind, observed = doc.xref_get_key(7, 'Alt')
    assert kind == 'string' and observed == case['expected'], (case, kind, observed)
    assert doc.xref_get_key(12, 'Alt')[1] == 'a² + b²'
    print(case['name'] + ': ' + repr(actual))
    doc.close()
print(f"{len(fixture['textStrings'])} shared tagged Alt fixtures and unchanged sibling verified by pypdf and MuPDF")
