import hashlib,json,sys
from pathlib import Path
import fitz
from pypdf import PdfReader
p=Path(sys.argv[1])
r=PdfReader(p,strict=True)
with fitz.open(p) as doc:
    assert len(r.pages)==len(doc)==2
    for i,page in enumerate(doc):
        assert [float(x) for x in r.pages[i].mediabox]==[0,0,100,80]
        assert b"re" in [op for _,op in r.pages[i].get_contents().operations]
        pixel=page.get_pixmap(alpha=False).pixel(50,40)[:3]
        assert pixel==((255,0,0) if i==0 else (0,0,255)),pixel
print(json.dumps({"sha256":hashlib.sha256(p.read_bytes()).hexdigest(),"pages":2,"size":[100,80],"colors":["red","blue"],"readers":["pypdf","pymupdf"]}))
