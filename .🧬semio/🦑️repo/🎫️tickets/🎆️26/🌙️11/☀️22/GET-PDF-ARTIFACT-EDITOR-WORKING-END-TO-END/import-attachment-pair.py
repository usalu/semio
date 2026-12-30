from pathlib import Path
import sys
import fitz
from pypdf import PdfReader
root=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).parent / "🗑️generated/import-attachment-pair"
root.mkdir(parents=True,exist_ok=True)
for name,size in (("small",32),("large",786469)):
    payload=(b"abcd"*((size+3)//4))[:size]
    d=fitz.open();d.new_page();d.embfile_add("sample.bin",payload,filename="sample.bin");path=root/(name+".pdf");d.save(path,deflate=True);d.close()
    r=PdfReader(path);values=r.attachments["sample.bin"];assert payload in values and len(r.pages)==1
    with fitz.open(path) as d: assert d.embfile_get("sample.bin")==payload
    print(name,path.stat().st_size,len(payload))
