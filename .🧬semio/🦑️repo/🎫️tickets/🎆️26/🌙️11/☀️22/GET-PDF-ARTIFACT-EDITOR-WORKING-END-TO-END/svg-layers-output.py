import hashlib, json, sys, xml.etree.ElementTree as ET
from pathlib import Path
import fitz
from pypdf import PdfReader

VISIBLE = ("PAGEPUBLIC", "GROUppUBLIC", "FORMPUBLIC")
HIDDEN = ("PAGEPRIVATE", "FORMPRIVATE", "XOBJECTPRIVATE")
ALL = VISIBLE + HIDDEN

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def source(path):
    assert path.stat().st_size <= 2000000
    pdf = PdfReader(path, strict=True)
    assert len(pdf.pages) == 1
    all_words = set(pdf.pages[0].extract_text().split())
    assert all_words == set(ALL), all_words
    with fitz.open(path) as doc:
        assert len(doc) == 1
        visible = set(doc[0].get_text().split())
        assert visible == set(VISIBLE), visible
    return {"sha256": sha(path), "pages": 1, "all": sorted(all_words), "visible": sorted(visible), "readers": ["pypdf", "pymupdf"]}

def svg(path):
    assert path.stat().st_size <= 2000000
    root = ET.fromstring(path.read_bytes())
    assert root.tag == "{http://www.w3.org/2000/svg}svg"
    texts = ["".join(n.itertext()) for n in root.iter("{http://www.w3.org/2000/svg}text")]
    flat = "".join(texts)
    assert all(flat.count(word) == 1 for word in VISIBLE), texts
    assert all(word not in flat for word in HIDDEN), texts
    return {"sha256": sha(path), "visible": list(VISIBLE), "hidden": [], "textNodes": len(texts), "reader": "python-xml"}

def text(path):
    assert path.stat().st_size <= 2000000
    contents = path.read_text(encoding="utf-8")
    assert all(contents.count(word) == 1 for word in ALL), contents
    return {"sha256": sha(path), "all": sorted(ALL), "reader": "utf8"}

print(json.dumps({"source": source, "svg": svg, "text": text}[sys.argv[1]](Path(sys.argv[2]))))
