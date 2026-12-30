"""📄️ Neutral PDF fixture and independent saved-file reader check."""
from pathlib import Path
import sys
import pymupdf
from pypdf import PdfReader

path=Path(sys.argv[2])
if sys.argv[1]=="make":
    path.parent.mkdir(parents=True,exist_ok=True)
    document=pymupdf.open()
    page=document.new_page(width=612,height=792)
    page.insert_text((72,100),"Neutral source page",fontsize=18)
    document.save(path,deflate=True)
    document.close()
elif sys.argv[1]=="check":
    reader=PdfReader(path)
    assert len(reader.pages)==1
    assert "Neutral source page" in reader.pages[0].extract_text()
    assert "Privacy edit" in reader.pages[0].extract_text()
    with pymupdf.open(path) as document:
        assert len(document)==1
        assert "Neutral source page" in document[0].get_text()
        assert "Privacy edit" in document[0].get_text()
    print("both independent PDF readers passed")
else:
    raise SystemExit("make|check <path>")
