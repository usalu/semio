import hashlib,json,sys
from pathlib import Path
import fitz
from pypdf import PdfReader
sizes=[[220,160],[260,150],[180,200],[280,130]]
colors=[(1,0,0),(0,1,0),(0,0,1),(1,0,1)]
checking=len(sys.argv)==3 and sys.argv[1]=="check"
p=Path(sys.argv[2] if checking else sys.argv[1])
if not checking:
    doc=fitz.open()
    for (width,height),color in zip(sizes,colors):
        page=doc.new_page(width=width,height=height)
        page.draw_rect(fitz.Rect(10,10,30,30),color=color,fill=color)
    doc.save(p);doc.close()
reader=PdfReader(p,strict=True)
with fitz.open(p) as other:
    assert len(reader.pages)==len(other)==4
    for i,page in enumerate(other):
        assert [float(x) for x in reader.pages[i].mediabox]==[0,0,*sizes[i]]
        pix=page.get_pixmap(alpha=False)
        assert pix.pixel(20,20)[:3]==tuple(round(x*255) for x in colors[i])
        assert pix.pixel(sizes[i][0]//2,sizes[i][1]//2)[:3]==(255,255,255)
print(json.dumps({"sha256":hashlib.sha256(p.read_bytes()).hexdigest(),"sizes":sizes,"colors":["red","green","blue","magenta"],"readers":["pypdf","pymupdf"]}))
