"""🧺️ Writes the resource sweep documents (pymupdf) into argv[1]: `res-doc.pdf` (text in Helvetica, a PNG image, an outline, a layer) and `res-type3.pdf` (a Type3 font), `res-mesh.pdf` (a free-form triangle mesh shading), `res-gs.pdf` (an ExtGState, a Pattern and a ColorSpace on the page).
usage: uv run --offline --with pymupdf==1.26.7 python -I resources-fixture.py <out dir>"""
import pathlib, sys, pymupdf
out = pathlib.Path(sys.argv[1])

def base(text="Resource Fixture"):
    d = pymupdf.open(); p = d.new_page(width=612, height=792)
    p.insert_text((72, 72), text, fontname="helv", fontsize=18)
    return d, p

d, p = base()
pix = pymupdf.Pixmap(pymupdf.csRGB, pymupdf.IRect(0, 0, 8, 8), False); pix.set_rect(pix.irect, (0, 128, 255))
p.insert_image(pymupdf.Rect(400, 150, 480, 230), pixmap=pix)
d.set_toc([[1, "Start", 1]])
g = d.add_ocg("Layer One", on=True)
p.insert_text((72, 120), "Optional content", fontname="helv", fontsize=12, oc=g)
d.save(str(out / "res-doc.pdf"), garbage=1, deflate=False)

d, p = base("Embedded font source")
thesis = next(pathlib.Path("✏️s").glob("*plugins/*stdio/*artifacts/*pdf/*standards/*1.7/*subsets/*base/*assets/*bachelor-thesis/*.pdf"))
with pymupdf.open(thesis) as source:
    _, extension, _, program = source.extract_font(791)
    assert extension == "ttf" and len(program) == 48780
    source_font = p.insert_font(fontname="SourceTT", fontbuffer=program)
    descriptor = source.xref_get_key(791, "FontDescriptor")[1]
    font_descriptor = source.xref_object(int(descriptor.split()[0]))
    stream = d.get_new_xref()
    d.update_object(stream, f"<< /Length1 {len(program)} >>")
    d.update_stream(stream, program, compress=False)
    embedded = d.get_new_xref()
    d.update_object(embedded, font_descriptor)
    d.xref_set_key(embedded, "FontFile2", f"{stream} 0 R")
    d.update_object(source_font, f"<< /Type /Font /Subtype /TrueType /BaseFont /ULVLGZ+Consolas /FontDescriptor {embedded} 0 R /FirstChar 65 /LastChar 65 /Widths [600] /Encoding /WinAnsiEncoding >>")
d.save(str(out / "res-font-reference.pdf"), garbage=1, expand=255)

d, p = base("Type3 host")
glyph = d.get_new_xref(); d.update_object(glyph, "<< >>"); d.update_stream(glyph, b"1000 0 0 0 750 750 d1 0 0 750 750 re f")
font = d.get_new_xref()
d.update_object(font, f"<< /Type /Font /Subtype /Type3 /FontBBox [0 0 750 750] /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << /sq {glyph} 0 R >> /Encoding << /Type /Encoding /Differences [97 /sq] >> /FirstChar 97 /LastChar 97 /Widths [1000] >>")
d.xref_set_key(int(d.xref_get_key(p.xref, "Resources")[1].split()[0]), "Font/T3", f"{font} 0 R")
cont = d.get_new_xref(); d.update_object(cont, "<< >>"); d.update_stream(cont, b"BT /T3 24 Tf 72 600 Td (aaa) Tj ET")
d.xref_set_key(p.xref, "Contents", f"[{p.get_contents()[0]} 0 R {cont} 0 R]")
d.save(str(out / "res-type3.pdf"), garbage=0, deflate=False)

d, p = base("Mesh host")
import struct
vertices = b"".join(struct.pack(">BHHBBB", 0, int(x), int(y), r, g_, b) for x, y, r, g_, b in [(100, 100, 255, 0, 0), (60000, 100, 0, 255, 0), (100, 60000, 0, 0, 255)])
sh = d.get_new_xref()
d.update_object(sh, "<< /ShadingType 4 /ColorSpace /DeviceRGB /BitsPerCoordinate 16 /BitsPerComponent 8 /BitsPerFlag 8 /Decode [0 612 0 792 0 1 0 1 0 1] >>")
d.update_stream(sh, vertices)
d.xref_set_key(int(d.xref_get_key(p.xref, "Resources")[1].split()[0]), "Shading/Sh0", f"{sh} 0 R")
cont = d.get_new_xref(); d.update_object(cont, "<< >>"); d.update_stream(cont, b"q /Sh0 sh Q")
d.xref_set_key(p.xref, "Contents", f"[{p.get_contents()[0]} 0 R {cont} 0 R]")
d.save(str(out / "res-mesh.pdf"), garbage=0, deflate=False)

for n in ("res-doc", "res-type3", "res-mesh"):
    c = pymupdf.open(str(out / f"{n}.pdf")); c[0].get_pixmap(dpi=40); print("ok", n, c.page_count, [f[3] for f in c[0].get_fonts()])

d, p = base("State host")
def obj(body, stream=None):
    x = d.get_new_xref(); d.update_object(x, body)
    if stream is not None: d.update_stream(x, stream)
    return x
gs = obj("<< /Type /ExtGState /ca 1 /CA 1 /LW 1 >>")
pat = obj("<< /Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 10 10] /XStep 10 /YStep 10 /Resources << >> >>", b"0 0 1 rg 0 0 5 5 re f")
fn = obj("<< /FunctionType 2 /Domain [0 1] /C0 [1 1 1] /C1 [1 0 0] /N 1 >>")
cs = d.get_new_xref(); d.update_object(cs, f"[/Separation /Spot /DeviceRGB {fn} 0 R]")
rx = int(d.xref_get_key(p.xref, "Resources")[1].split()[0])
d.xref_set_key(rx, "ExtGState/GS0", f"{gs} 0 R"); d.xref_set_key(rx, "Pattern/P0", f"{pat} 0 R"); d.xref_set_key(rx, "ColorSpace/CS0", f"{cs} 0 R")
g = d.add_ocg("Layer One", on=True)
d.xref_set_key(rx, "Properties/MC0", f"{g} 0 R")
cont = obj("<< >>", b"q /GS0 gs 1 0 0 rg 72 300 100 50 re f Q /Pattern cs /P0 scn 72 200 100 50 re f /CS0 cs 0.5 sc 72 100 100 50 re f /OC /MC0 BDC 300 100 50 50 re f EMC")
d.xref_set_key(p.xref, "Contents", f"[{p.get_contents()[0]} 0 R {cont} 0 R]")
d.save(str(out / "res-state.pdf"), garbage=0, deflate=False)
c = pymupdf.open(str(out / "res-state.pdf")); c[0].get_pixmap(dpi=40); print("ok res-state")
