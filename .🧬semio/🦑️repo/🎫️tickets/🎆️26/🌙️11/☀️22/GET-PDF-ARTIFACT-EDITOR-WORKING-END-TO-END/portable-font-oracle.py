"""🔤️ Build and independently inspect a portable, deliberately large TrueType PDF fixture."""
import hashlib
import io
import json
from pathlib import Path
import random
import sys

import pymupdf
from pypdf import PdfReader
from fontTools.ttLib import TTFont, newTable
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools import subset

def digest(data):
    return hashlib.sha256(data).hexdigest()

def glyph_signature(font, name):
    glyphs = font.getGlyphSet()
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    return repr(pen.value)

def expected_shapes(path):
    font = TTFont(path)
    cmap = font.getBestCmap()
    return font["head"].unitsPerEm, {glyph_signature(font, cmap[ord(ch)]) for ch in "quick"}

def matches(raw, upm, shapes):
    try:
        font = TTFont(io.BytesIO(raw))
        if font["head"].unitsPerEm != upm:
            return False
        return shapes <= {glyph_signature(font, name) for name in font.getGlyphOrder()}
    except Exception:
        return False

def font_name(name):
    name = str(name).lstrip("/")
    return "".join(ch.lower() for ch in name.split("+", 1)[-1] if ch.isalnum())

def fixture(folder, seed):
    folder.mkdir(parents=True, exist_ok=True)
    data = random.Random(261126).randbytes(400_000)
    font = TTFont(seed, recalcTimestamp=False)
    assert all(c in font.getBestCmap() for c in map(ord, "quick"))
    table = newTable("TST1")
    table.data = data
    font["TST1"] = table
    target = folder / "large-font.ttf"
    font.save(target, reorderTables=False)
    loaded = TTFont(target)
    assert loaded["TST1"].data == data and all(c in loaded.getBestCmap() for c in map(ord, "quick"))
    assert target.stat().st_size > 262_144
    document = pymupdf.open()
    page = document.new_page(width=612, height=792)
    page.draw_rect(pymupdf.Rect(40,40,120,120), color=None, fill=(1,0,0))
    page.insert_text((72,160), "quick portable font", fontsize=24)
    word = next(word[:4] for word in page.get_text("words") if word[4] == "quick")
    document.save(folder / "source.pdf", deflate=True)
    document.close()
    info = {"fontBytes":target.stat().st_size,"fontSha256":digest(target.read_bytes()),"tableSha256":digest(data),"quick":word,"minFontBytes":262144}
    (folder / "fixture.json").write_text(json.dumps(info,indent=2))
    print(json.dumps(info))

def check(path, fixture_dir):
    upm, shapes = expected_shapes(fixture_dir / "large-font.ttf")
    reader = PdfReader(path)
    assert len(reader.pages) == 1
    used = {}
    def visit(text, cm, tm, font, size):
        if font and text:
            name = font_name(font.get("/BaseFont", ""))
            used[name] = used.get(name, "") + text
    assert "quick" in reader.pages[0].extract_text(visitor_text=visit)
    selected = {name for name, text in used.items() if "quick" in text}
    assert selected, "pypdf did not associate quick with a font"
    fonts = reader.pages[0]["/Resources"]["/Font"].get_object()
    pypdf_found = []
    for value in fonts.values():
        font = value.get_object()
        if font_name(font.get("/BaseFont", "")) not in selected:
            continue
        candidates = [font] + [item.get_object() for item in font.get("/DescendantFonts", [])]
        for candidate in candidates:
            descriptor = candidate.get("/FontDescriptor")
            if not descriptor:
                continue
            descriptor = descriptor.get_object()
            for key in ("/FontFile2", "/FontFile3"):
                if key not in descriptor:
                    continue
                raw = descriptor[key].get_object().get_data()
                if matches(raw,upm,shapes):
                    pypdf_found.append({"bytes":len(raw),"sha256":digest(raw)})
    assert pypdf_found, "pypdf selected font does not contain the source glyph outlines"
    with pymupdf.open(path) as document:
        page = document[0]
        assert "quick" in page.get_text()
        spans = [span for block in page.get_text("dict")["blocks"] if "lines" in block for line in block["lines"] for span in line["spans"]]
        selected = {font_name(span["font"]) for span in spans if "quick" in span["text"]}
        assert selected, "MuPDF did not associate quick with a font"
        mupdf_found = []
        for record in page.get_fonts(full=True):
            if font_name(record[3]) not in selected:
                continue
            raw = document.extract_font(record[0])[3]
            if raw and matches(raw,upm,shapes):
                mupdf_found.append({"bytes":len(raw),"sha256":digest(raw)})
        assert mupdf_found, "MuPDF selected font does not contain the source glyph outlines"
    assert {item["sha256"] for item in pypdf_found} & {item["sha256"] for item in mupdf_found}
    print(json.dumps({"pypdf":pypdf_found,"mupdf":mupdf_found}))

def selftest(folder):
    source = folder / "large-font.ttf"
    font = TTFont(source, recalcTimestamp=False)
    options = subset.Options()
    options.drop_tables += ["TST1"]
    worker = subset.Subsetter(options=options)
    worker.populate(text="quick")
    worker.subset(font)
    small = folder / "subset.ttf"
    font.save(small)
    assert "TST1" not in TTFont(small)
    for label, path in (("full",source),("subset",small)):
        doc = pymupdf.open()
        page = doc.new_page()
        page.insert_font(fontname="portable", fontfile=str(path))
        page.insert_text((72,100), "quick", fontname="portable")
        output = folder / ("oracle-" + label + ".pdf")
        doc.save(output, deflate=True)
        doc.close()
        check(output, folder)

if sys.argv[1] == "fixture":
    fixture(Path(sys.argv[2]), Path(sys.argv[3]))
elif sys.argv[1] == "check":
    check(Path(sys.argv[2]), Path(sys.argv[3]))
elif sys.argv[1] == "selftest":
    selftest(Path(sys.argv[2]))
else:
    raise SystemExit("fixture <dir> <seed.ttf> | check <saved.pdf> <dir> | selftest <dir>")
