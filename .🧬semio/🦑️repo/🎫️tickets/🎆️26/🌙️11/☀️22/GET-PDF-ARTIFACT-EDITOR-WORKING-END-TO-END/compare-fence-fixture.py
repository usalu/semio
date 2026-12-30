"""📄️ Deterministic PDFs for the opt-in Compare cancellation/fence journey."""
from pathlib import Path
import random
import sys
import pymupdf
from pypdf import PdfReader

root=Path(sys.argv[1])
root.mkdir(parents=True,exist_ok=True)
def make(path,text,pages=1,attachment=False):
    doc=pymupdf.open()
    for i in range(pages):
        page=doc.new_page(width=612,height=792)
        page.insert_text((72,100),text if i==0 else f"Prior page {i+1}",fontsize=18)
    if attachment:
        doc.embfile_add("neutral.bin",random.Random(261126).randbytes(1_000_000))
    doc.save(path,deflate=True)
    doc.close()
make(root/"target.pdf","Baseline document")
make(root/"old.pdf","RareOldMarker",pages=120,attachment=True)
make(root/"next.pdf","DistinctNewDocument")
for name,text,count in [("target.pdf","Baseline document",1),("old.pdf","RareOldMarker",120),("next.pdf","DistinctNewDocument",1)]:
    path=root/name
    with pymupdf.open(path) as a:
        assert len(a)==count and text in a[0].get_text()
    b=PdfReader(path)
    assert len(b.pages)==count and text in b.pages[0].extract_text()
print("three neutral Compare PDFs validated by both readers")
