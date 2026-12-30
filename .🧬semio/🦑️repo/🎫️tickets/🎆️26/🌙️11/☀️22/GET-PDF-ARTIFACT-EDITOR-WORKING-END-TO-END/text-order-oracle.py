import hashlib, json, sys
from pathlib import Path
import fitz
from pypdf import PdfReader

EXPECTED = ["CAFÉ ONE","","GRÖSSE THREE"]
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def pdf(p):
    reader = PdfReader(p, strict=True)
    assert len(reader.pages) == 3
    a = [page.extract_text().strip() for page in reader.pages]
    with fitz.open(p) as doc:
        assert len(doc) == 3
        b = [page.get_text().strip() for page in doc]
        pixels = [hashlib.sha256(page.get_pixmap(alpha=False).samples).hexdigest() for page in doc]
        sizes = [[float(v) for v in page.rect] for page in doc]
    assert a == b == EXPECTED, (a, b)
    assert sizes == [[0.0,0.0,200.0,160.0]] * 3
    assert len(set(pixels)) == 3
    return {"sha256": sha(p), "pages": a, "pixels": pixels, "sizes": sizes, "readers": ["pypdf","pymupdf"]}
def fixture(p):
    doc = fitz.open()
    for word in EXPECTED:
        page = doc.new_page(width=200,height=160)
        if word: page.insert_text((25,60),word,fontname="helv",fontsize=16)
    doc.save(p)
    doc.close()
    return pdf(p)
def saved(source,p):
    a,b=pdf(source),pdf(p)
    assert a["pages"] == b["pages"] and a["pixels"] == b["pixels"] and a["sizes"] == b["sizes"]
    return b
def text(p, mode):
    expected = {"all": [0, 1, 2], "selected": [2, 1, 0, 2]}[mode]
    expected = "\f".join(EXPECTED[index] + "\n" for index in expected).encode("utf-8")
    data=p.read_bytes()
    assert data == expected, (data,expected)
    return {"sha256":sha(p),"mode":mode,"hex":data.hex(),"encoding":"UTF-8"}
mode=sys.argv[1]
if mode=="fixture": result=fixture(Path(sys.argv[2]))
elif mode=="saved": result=saved(Path(sys.argv[2]),Path(sys.argv[3]))
elif mode in ("all","selected"): result=text(Path(sys.argv[2]),mode)
else: raise SystemExit("unknown mode")
print(json.dumps(result))
