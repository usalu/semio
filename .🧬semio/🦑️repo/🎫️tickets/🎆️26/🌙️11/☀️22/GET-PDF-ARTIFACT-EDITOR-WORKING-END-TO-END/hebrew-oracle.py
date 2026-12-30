"""🔎 Check authored Hebrew with MuPDF and fontTools."""
import io
import json
import re
import sys
from pathlib import Path

import fitz
from fontTools.pens.boundsPen import BoundsPen
from fontTools.ttLib import TTFont


def base_font(name):
    """🔤 Match a PDF subset to its renderer font."""
    return re.sub(r"[^a-z0-9]", "", name.split("+", 1)[-1].lower())

fixture = json.loads(Path(__file__).with_name("hebrew-fixture.json").read_text())
mode, path = sys.argv[1:3]
if mode == "fixture":
    doc = fitz.open()
    doc.new_page(width=fixture["width"], height=fixture["height"])
    doc.save(path)
else:
    doc = fitz.open(path)
    page = doc[0]
    text = page.get_text()
    chars = [c for block in page.get_text("rawdict")["blocks"] if "lines" in block for line in block["lines"] for span in line["spans"] for c in span["chars"] if c["c"] in fixture["text"] and c["c"] != " "]
    boxes = [c["bbox"] for c in chars]
    trace = [(char[2][0], chr(char[0]), base_font(span["font"]), char[1]) for span in page.get_texttrace() for char in span["chars"] if char[0] >= 0 and chr(char[0]) in fixture["text"]]
    visual = "".join(char for _, char, _, _ in sorted(trace, reverse=True))
    expected = {(font, glyph) for _, char, font, glyph in trace if char != " "}
    outlined = set()
    embedded = []
    for row in page.get_fonts(full=True):
        info = doc.extract_font(row[0])
        if not info or not info[3]:
            continue
        try:
            font = TTFont(io.BytesIO(info[3]))
            cmap = font.getBestCmap() or {}
            order = font.getGlyphOrder()
            glyph_set = font.getGlyphSet()
            for owner, glyph in expected:
                if owner != base_font(info[0]) or not 0 < glyph < len(order):
                    continue
                pen = BoundsPen(glyph_set)
                glyph_set[order[glyph]].draw(pen)
                if pen.bounds:
                    outlined.add((owner, glyph))
            embedded.append({"name": info[0], "glyphs": len(order), "hebrewCmap": sum(ord(c) in cmap for c in set(fixture["text"]) if c != " ")})
        except Exception:
            continue
    pix = page.get_pixmap(alpha=False)
    samples = pix.samples
    ink = sum(1 for i in range(0, len(samples), pix.n) if min(samples[i:i + 3]) < 200)
    ok = (
        fixture["text"] in text and visual == fixture["text"]
        and len(boxes) == len(fixture["text"].replace(" ", ""))
        and all(b[2] > b[0] and b[3] > b[1] for b in boxes)
        and len(expected) == len(set(fixture["text"]) - {" "})
        and outlined == expected and ink > 0
    )
    print(json.dumps({"ok": ok, "text": text, "visualText": visual, "boxes": boxes, "embedded": embedded, "outlinedGlyphs": len(outlined), "inkPixels": ink}, ensure_ascii=False))
    sys.exit(0 if ok else 1)
