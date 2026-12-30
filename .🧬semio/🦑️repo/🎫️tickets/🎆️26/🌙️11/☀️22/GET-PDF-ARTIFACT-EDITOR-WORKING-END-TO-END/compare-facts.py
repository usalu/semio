"""🔬️ What two saved PDFs hold, and whether they are the same file apart from what varies from save to save.

usage: compare-facts.py <a.pdf> <b.pdf>  -> JSON {identical, ignored, equalBytes, equalContent, differences}
Only patterns that actually differ are masked, and each one used is named. @see ./compare-reload.ts"""
import hashlib, json, re, sys
import pymupdf

MASKS = [("ModDate", rb"/ModDate\s*\([^)]*\)"), ("CreationDate", rb"/CreationDate\s*\([^)]*\)"), ("trailer ID", rb"/ID\s*\[\s*<[0-9A-Fa-f]*>\s*<[0-9A-Fa-f]*>\s*\]"),
         ("XMP dates", rb"<xmp:(?:ModifyDate|CreateDate|MetadataDate)>[^<]*</xmp:\w+>"), ("XMP ids", rb"<xmpMM:(?:DocumentID|InstanceID)>[^<]*</xmpMM:\w+>"), ("annotation dates", rb"/M\s*\(D:[^)]*\)")]


def number(value):
    if isinstance(value, float):
        return round(value, 3)
    if isinstance(value, (pymupdf.Rect, pymupdf.Point, pymupdf.Quad, tuple, list)):
        return [number(entry) for entry in value]
    return value


def facts(path):
    document = pymupdf.open(path)
    pages = []
    for page in document:
        pages.append({
            "size": number(page.rect), "rotation": page.rotation,
            "text": [[number(block[:4]), block[4]] for block in page.get_text("blocks")],
            "drawings": [{key: number(value) for key, value in drawing.items() if key in ("type", "rect", "fill", "color", "width", "items", "fill_opacity", "stroke_opacity", "dashes", "even_odd")} for drawing in page.get_drawings()],
            "images": [[hashlib.sha256(document.extract_image(image[0])["image"]).hexdigest()[:16], number(page.get_image_rects(image[0]))] for image in page.get_images(full=True)],
            "fields": [[widget.field_name, widget.field_type_string, str(widget.field_value), number(widget.rect)] for widget in page.widgets()],
            "annotations": [[annotation.type[1], number(annotation.rect), annotation.info.get("content", ""), number(annotation.vertices or [])] for annotation in page.annots()],
            "pixels": hashlib.sha256(page.get_pixmap(dpi=48).samples).hexdigest()[:16],
        })
    return {"pages": len(pages), "outline": document.get_toc(), "metadata": {key: value for key, value in document.metadata.items() if key not in ("creationDate", "modDate")}, "page": pages}


first, second = (open(path, "rb").read() for path in sys.argv[1:3])
ignored, a, b = [], first, second
if a != b:
    for name, pattern in MASKS:
        if re.findall(pattern, a) != re.findall(pattern, b):
            ignored.append(name)
            a, b = re.sub(pattern, b"", a), re.sub(pattern, b"", b)
one, two = facts(sys.argv[1]), facts(sys.argv[2])
differences = [key for key in ("pages", "outline", "metadata") if one[key] != two[key]]
for index, (left, right) in enumerate(zip(one["page"], two["page"])):
    differences += [f"page {index + 1} {key}" for key in left if left[key] != right[key]]
print(json.dumps({"identical": first == second, "equalBytes": a == b, "ignored": ignored if a == b else [], "equalContent": not differences, "differences": differences[:20], "pages": one["pages"], "bytes": [len(first), len(second)]}))
