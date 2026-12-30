"""🧾️ What a PDF holds, read by pypdf, for comparing the file saved before a reload with the one saved after it.

usage: fidelity-oracle.py fixtures <dir> | dump <pdf> [password]
"""
import json
import pathlib
import sys

import pymupdf
import pypdf


def fixtures(folder):
    folder.mkdir(parents=True, exist_ok=True)
    doc = pymupdf.open()
    for index, body in enumerate(["Rich page one", "Rich page two"]):
        page = doc.new_page(width=612, height=792)
        page.insert_text((72, 200), body, fontsize=24)
    doc[1].set_rotation(90)
    doc.set_metadata({"title": "Rich Title", "author": "Rich Author", "subject": "Rich Subject", "keywords": "rich, keywords"})
    doc[0].add_text_annot((300, 100), "Rich note")
    doc[0].add_highlight_annot(pymupdf.Rect(72, 180, 250, 206))
    widget = pymupdf.Widget()
    widget.field_name, widget.field_type, widget.field_value = "name", pymupdf.PDF_WIDGET_TYPE_TEXT, "Rich value"
    widget.rect = pymupdf.Rect(72, 300, 300, 324)
    doc[0].add_widget(widget)
    doc.embfile_add("rich.txt", b"attached bytes", filename="rich.txt", desc="Rich attachment")
    doc.set_toc([[1, "Rich one", 1], [1, "Rich two", 2]])
    doc.set_page_labels([{"startpage": 0, "prefix": "R-", "style": "D", "firstpagenum": 1}])
    doc.save(str(folder / "rich.pdf"), deflate=False)
    doc.save(str(folder / "rich-locked.pdf"), encryption=pymupdf.PDF_ENCRYPT_AES_256, user_pw="Zq7-Kestrel-9913", owner_pw="owner")


def dump(path, password=""):
    reader = pypdf.PdfReader(path)
    encrypted = reader.is_encrypted
    if encrypted:
        reader.decrypt(password)
    root = reader.trailer["/Root"]
    fields = reader.get_fields() or {}
    pages = [{
        "text": " ".join(page.extract_text().split()),
        "rotation": page.rotation % 360,
        "annotations": sorted(f"{a.get_object()['/Subtype']} {a.get_object().get('/Contents', '')}".strip() for a in page.get("/Annots", [])),
    } for page in reader.pages]
    xmp = root.get("/Metadata")
    print(json.dumps({
        "encrypted": encrypted,
        "info": {str(key): str(value) for key, value in (reader.metadata or {}).items() if str(key) in ("/Title", "/Author", "/Subject", "/Keywords")},
        "xmp": len(xmp.get_object().get_data()) if xmp else 0,
        "pages": pages,
        "fields": {name: str(field.value) for name, field in fields.items()},
        "attachments": {name: [data.decode("latin-1") for data in contents] for name, contents in reader.attachments.items()},
        "outline": [item.title for item in reader.outline if not isinstance(item, list)],
        "labels": list(reader.page_labels),
    }, ensure_ascii=False))


if __name__ == "__main__":
    command, *arguments = sys.argv[1:]
    fixtures(pathlib.Path(arguments[0])) if command == "fixtures" else dump(*arguments)
