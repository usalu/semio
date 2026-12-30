"""Second reader report on a saved PDF: structure, text, fields, annotations, filters, and a render of page one."""
import sys, re, pymupdf, pypdf
path = sys.argv[1]
doc = pymupdf.open(path)
print("size", len(open(path, "rb").read()), "pages", doc.page_count, "repaired", doc.is_repaired, "meta", {k: v for k, v in doc.metadata.items() if v})
print("toc", doc.get_toc())
for i, page in enumerate(doc):
    print("page", i + 1, page.rect, "rot", page.rotation, "annots", [a.type[1] for a in page.annots()], "widgets", [(w.field_name, w.field_value) for w in page.widgets()], "links", len(page.get_links()))
    if i < int(sys.argv[3] if len(sys.argv) > 3 else 1):
        print(repr(page.get_text()[:700]))
filters = {}
for x in range(1, doc.xref_length()):
    if doc.xref_is_stream(x):
        key = doc.xref_get_key(x, "Filter")[1]
        n, b = filters.get(key, (0, 0))
        filters[key] = (n + 1, b + len(doc.xref_stream_raw(x)))
print("streams (filter: count, bytes)", filters)
reader = pypdf.PdfReader(path, strict=True)
print("pypdf strict pages", len(reader.pages), "fields", list((reader.get_fields() or {}).keys()))
if len(sys.argv) > 2:
    doc[0].get_pixmap(dpi=72).save(sys.argv[2])
