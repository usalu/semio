import contextlib
import importlib.util
import io
from pathlib import Path
import subprocess
import sys
import pymupdf

here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('reload_oracle', here / 'reload-large-oracle.py')
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
source = here / '🗑️generated' / 'fixtures' / 'reload-large' / 'reload-1200k.pdf'
out = here / '🗑️generated' / 'reload-large-evidence-test'
out.mkdir(parents=True, exist_ok=True)
saved = out / 'edited.pdf'
with pymupdf.open(source) as document:
    page = document[0]
    page.insert_text((72, 220), 'Edit one')
    page.insert_text((72, 240), 'Edit two')
    document.save(saved, deflate=True)
witness = oracle.structured('1200k', str(source), str(saved))
assert witness['source']['images'] == 6 and witness['source']['sha256'] != witness['saved']['sha256']
structured_cli = subprocess.run([sys.executable, '-I', str(here / 'reload-large-oracle.py'), '--json', '1200k', str(source), str(saved)], text=True, capture_output=True, check=True)
import json
assert json.loads(structured_cli.stdout) == witness
legacy = subprocess.run([sys.executable, '-I', str(here / 'reload-large-oracle.py'), str(source), str(saved), 'Edit one', 'Edit two'], text=True, capture_output=True, check=True)
assert legacy.stdout.strip() == '1 pages with original image pixels, positions and text verified by MuPDF and pypdf'
wrong = out / 'reload-1200k.pdf'
with pymupdf.open(source) as document:
    xref = document[0].get_image_info(xrefs=True)[0]['xref']
    samples = bytearray(document.xref_stream(xref))
    samples[0] ^= 1
    document.update_stream(xref, samples, compress=True)
    document.save(wrong, deflate=True)
for label, function in [('wrong samples', lambda: oracle.structured('1200k', str(wrong), str(saved))), ('wrong size', lambda: oracle.structured('3m', str(source), str(saved))), ('missing second edit', lambda: oracle.structured('1200k', str(source), str(source)))]:
    try:
        function()
    except ValueError:
        print(label + ': rejected')
    else:
        raise AssertionError(label + ' accepted')
for size in ('3m', '8m'):
    original = source.with_name('reload-' + size + '.pdf')
    edited = out / ('edited-' + size + '.pdf')
    try:
        with pymupdf.open(original) as document:
            page = document[0]
            page.insert_text((72, 220), 'Edit one')
            page.insert_text((72, 240), 'Edit two')
            document.save(edited, deflate=True)
        witness = oracle.structured(size, str(original), str(edited))
        print(size, witness['source']['images'], 'images verified by both readers')
    finally:
        edited.unlink(missing_ok=True)
print('all real fixture sizes accepted; original text CLI preserved')
