"""Writes the live user test documents into the directory given as the first argument."""
import sys, pathlib, pymupdf
out = pathlib.Path(sys.argv[1])

def image():
    pix = pymupdf.Pixmap(pymupdf.csRGB, pymupdf.IRect(0, 0, 320, 200), False)
    for x in range(0, 320, 8):
        for y in range(0, 200, 8):
            pix.set_rect(pymupdf.IRect(x, y, x + 8, y + 8), (x % 256, y, 160))
    return pix.tobytes("png")

doc = pymupdf.open()
for n in range(1, 4):
    page = doc.new_page(width=595, height=842)
    page.insert_text((72, 80), f"Quarterly Report page {n}", fontsize=24, fontname="hebo")
    page.insert_textbox((72, 110, 520, 300), "The quick brown fox jumps over the lazy dog. Zürich Straße Größe café – “quotes” €100.\n" * 4, fontsize=11, fontname="helv")
    page.insert_text((72, 330), "Times italic sample", fontsize=14, fontname="tiit")
    page.insert_text((72, 350), "Courier sample 0123456789", fontsize=12, fontname="cour")
    page.insert_font(fontname="F0", fontfile="/System/Library/Fonts/Supplemental/Arial Unicode.ttf")
    page.insert_text((72, 380), "Embedded font Ωμέγα Привет fi fl", fontsize=14, fontname="F0")
    page.insert_image((72, 400, 392, 600), stream=image())
    page.draw_rect((72, 630, 252, 700), color=(1, 0, 0), fill=(1, 0.9, 0.2), width=3)
    page.draw_bezier((280, 640), (330, 560), (400, 760), (500, 660), color=(0, 0.3, 0.8), width=4)
first = doc[0]
for i, (kind, name) in enumerate([(pymupdf.PDF_WIDGET_TYPE_TEXT, "fullname"), (pymupdf.PDF_WIDGET_TYPE_CHECKBOX, "agree"), (pymupdf.PDF_WIDGET_TYPE_COMBOBOX, "country")]):
    w = pymupdf.Widget()
    w.field_type, w.field_name = kind, name
    w.rect = pymupdf.Rect(72, 730 + i * 30, 72 + (200 if i != 1 else 18), 752 + i * 30 - (4 if i == 1 else 0))
    if name == "country":
        w.choice_values = ["Switzerland", "Germany", "Austria"]
    first.add_widget(w)
first.add_text_annot((540, 80), "Please check the totals")
first.add_highlight_annot(first.search_for("Quarterly Report"))
first.insert_link({"kind": pymupdf.LINK_GOTO, "from": pymupdf.Rect(72, 310, 250, 335), "page": 2, "to": pymupdf.Point(0, 0)})
doc.set_toc([[1, "Introduction", 1], [2, "Details", 2], [1, "Appendix", 3]])
doc.set_metadata({"title": "Quarterly Report", "author": "Test Author"})
doc.save(out / "bigfont.pdf", garbage=3, deflate=True)
doc.subset_fonts()
doc.save(out / "report.pdf", garbage=3, deflate=True)
doc.save(out / "encrypted.pdf", encryption=pymupdf.PDF_ENCRYPT_AES_256, user_pw="secret", owner_pw="owner")
big = pymupdf.open()
for n in range(1, 301):
    page = big.new_page()
    page.insert_text((72, 80), f"Big document page {n}", fontsize=24)
    page.insert_textbox((72, 110, 520, 760), ("Lorem ipsum dolor sit amet, consectetur adipiscing elit. " * 40), fontsize=11)
big.save(out / "big-300.pdf", deflate=True)
photo = pymupdf.open()
pix = pymupdf.Pixmap(pymupdf.csRGB, pymupdf.IRect(0, 0, 2400, 3200), False)
pix.set_rect(pix.irect, (90, 140, 200))
for x in range(0, 2400, 40):
    pix.set_rect(pymupdf.IRect(x, x, x + 30, x + 600), (220, x % 255, 40))
jpg = pix.tobytes("jpg")
(out / "photo.jpg").write_bytes(jpg)
(out / "picture.png").write_bytes(image())
p = photo.new_page()
p.insert_image(p.rect, stream=jpg)
photo.save(out / "scan.pdf")
(out / "broken.pdf").write_bytes((out / "report.pdf").read_bytes()[:900])
pymupdf.open(out / "report.pdf")[0].get_pixmap(dpi=96).save(out / "reference-report-p1.png")
