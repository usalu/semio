"""🔬️ `make <pdf> <jpeg>` writes the probe document; `facts <pdf>` prints what pypdf reads of every page."""
import hashlib, json, sys
import pymupdf, pypdf

if sys.argv[1] == "make":
    document = pymupdf.open()
    first = document.new_page(width=612, height=792)
    first.insert_text((72, 200), "Zebra secret 4711", fontsize=18)
    first.insert_text((72, 300), "Kept line on page one", fontsize=18)
    first.insert_image(pymupdf.Rect(80, 350, 280, 550), filename=sys.argv[3])
    for number in (2, 3):
        document.new_page(width=612, height=792).insert_text((72, 200), f"Kept page {number}", fontsize=18)
    document.save(sys.argv[2])
else:
    reader, drawn = pypdf.PdfReader(sys.argv[2]), pymupdf.open(sys.argv[2])
    print(json.dumps({"pages": len(reader.pages), "text": [page.extract_text() for page in reader.pages], "pictures": [[hashlib.sha1(pymupdf.Pixmap(drawn, entry[0]).samples).hexdigest()[:12] for entry in page.get_images(full=True) if page.get_image_rects(entry[0])] for page in drawn], "contents": [[str(entry.get_object().get("/Contents")) for entry in page.get("/Annots", [])] for page in reader.pages], "annotations": [[str(entry.get_object()["/Subtype"]) for entry in page.get("/Annots", [])] for page in reader.pages]}))
