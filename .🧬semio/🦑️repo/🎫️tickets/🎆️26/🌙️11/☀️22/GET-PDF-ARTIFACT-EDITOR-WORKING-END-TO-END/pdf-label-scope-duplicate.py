from pathlib import Path
from hashlib import sha256
import json, sys
import fitz
from pypdf import PdfReader, PdfWriter
from pypdf.generic import NameObject, NumberObject

base = Path(sys.argv[1])
target = Path(sys.argv[2])
w = PdfWriter(clone_from=str(base))
w.pages[1][NameObject('/StructParents')] = NumberObject(0)
with target.open('wb') as f: w.write(f)
a, b = PdfReader(base, strict=True), PdfReader(target, strict=True)
assert [p['/StructParents'] for p in a.pages] == [0, 1]
assert [p['/StructParents'] for p in b.pages] == [0, 0]
for reader in (a, b):
    pages = reader.pages
    mcr = reader.root_object['/StructTreeRoot']['/K']['/K']
    assert mcr[0].raw_get('/Stm') == pages[0]['/Resources']['/XObject'].raw_get('/Reusable')
    assert mcr[0].raw_get('/Pg') == pages[0].indirect_reference and mcr[0]['/MCID'] == 5
    assert mcr[1].raw_get('/Pg') == pages[1].indirect_reference and mcr[1]['/MCID'] == 7
with fitz.open(base) as original, fitz.open(target) as modified:
    assert len(original) == len(modified) == 2
    for left, right in zip(original, modified):
        x, y = left.get_pixmap(alpha=False), right.get_pixmap(alpha=False)
        assert (x.width, x.height, x.samples) == (y.width, y.height, y.samples)
print(json.dumps({'sha256':sha256(target.read_bytes()).hexdigest(), 'sourceSha256':sha256(base.read_bytes()).hexdigest(), 'pageKeys':[0,0], 'mcrPreserved':True, 'pixelsIdentical':True, 'readers':['pypdf','pymupdf']}))
