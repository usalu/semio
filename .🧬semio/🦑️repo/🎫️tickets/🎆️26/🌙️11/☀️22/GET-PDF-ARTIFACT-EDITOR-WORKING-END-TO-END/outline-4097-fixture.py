import pathlib
from pypdf import PdfWriter, PdfReader
import fitz
root=pathlib.Path(__file__).parent
out=root/"🗑️generated"/"outline-4097.pdf"
w=PdfWriter()
w.add_blank_page(width=100,height=100)
w.add_blank_page(width=100,height=100)
for i in range(4097): w.add_outline_item(f"Bookmark {i}",1 if i==4096 else 0)
with out.open("wb") as f: w.write(f)
r=PdfReader(out,strict=True)
items=r.outline
assert len(items)==4097
assert r.get_destination_page_number(items[-1])==1
doc=fitz.open(out)
toc=doc.get_toc()
assert len(toc)==4097 and toc[-1][2]==2 and toc[-1][1]=="Bookmark 4096"
print("pypdf",len(items),"page",2,"mupdf",len(toc),"page",toc[-1][2],"bytes",out.stat().st_size)
