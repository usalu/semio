"""📕️ Oracle of the PDF writer: pikepdf (with the bundled qpdf) checks the structure of the written bytes and reads page boxes and metadata, PDFium renders them and extracts the text, reportlab measures the Helvetica advances with the Adobe metrics. Nothing is shared with the writer.

@see https://pikepdf.readthedocs.io/en/latest/
@see https://pypdfium2.readthedocs.io/
@see https://docs.reportlab.com/reportlab/userguide/ch1_intro/
@see ./🥒️.feature
@see ./🟦️.ts — the subject that writes the PDF
"""
import base64
import hashlib
import io
import json
import math
import re
from pathlib import Path

import pikepdf
import pypdfium2
from reportlab.pdfbase.pdfmetrics import stringWidth

from semio_repo_test import Adapter, Outcome

FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / "📕️pdf-reopen" / "🔣️.json"


def raw(ctx):
    return json.loads(ctx.subject_raw_bytes("typescript"))


def pdf_bytes(ctx, key="pdf"):
    return base64.b64decode(raw(ctx)[key])


def cents(value):
    return round(value * 100) / 100 + 0.0


def problems(pdf):
    found = [str(problem) for problem in pdf.check_pdf_syntax()]
    for stream in (item for item in pdf.objects if isinstance(item, pikepdf.Stream)):
        try:
            stream.read_bytes()
        except Exception as error:
            found.append("stream %s: %s" % (stream.objgen, error))
    return found


def structure(ctx):
    query = json.loads(FIXTURE.read_text(encoding="utf-8"))["metadata"]["queryTitle"]
    with pikepdf.open(io.BytesIO(pdf_bytes(ctx))) as pdf:
        info = pdf.docinfo
        subject = str(info.get("/Subject", ""))
        return Outcome({
            "problems": problems(pdf),
            "version": pdf.pdf_version,
            "pages": len(pdf.pages),
            "title": str(info.get("/Title", "")),
            "subjectPrefix": subject.startswith("Staffage walking-commuter, %s / %s, scale 1:100 (10 mm/m), t = 1.25 s" % (query["en"], query["de"])),
            "subjectRepresentation": re.search(r"representation Dark line / Dunkle Strichzeichnung, viewpoint [^,\n]+ / Seitenansicht, Physical drawing, to scale / Physikalische Zeichnung, ma", subject) is not None,
            "rawIdAbsent": re.search(r"dark-line", subject) is None,
            "mediaBoxes": [[cents(float(value)) for value in page.MediaBox] for page in pdf.pages],
        })


def render(ctx):
    document = pypdfium2.PdfDocument(pdf_bytes(ctx))
    image = document[0].render(scale=254 / 72).to_pil().convert("RGB")
    width, height = image.size
    pixels = image.load()
    top, bottom, left, right = math.inf, -math.inf, math.inf, -math.inf
    for y in range(height):
        for x in range(min(width, 300)):
            r, g, b = pixels[x, y]
            if r > 200 and g < 60 and b < 60:
                top, bottom, left, right = min(top, y), max(bottom, y), min(left, x), max(right, x)
    hatch = {pixels[x, y] for y in range(160, 320) for x in range(410, 490)}
    r, g, b = pixels[600, 240]
    return Outcome({
        "widthPx": abs(width - 800) <= 1,
        "heightPx": abs(height - 500) <= 1,
        "figureHeightMm": 17.8 < (bottom - top + 1) / 10 < 18.2,
        "figureWidthMm": 5.8 < (right - left + 1) / 10 < 6.2,
        "patternColours": len(hatch) > 2,
        "tint": 110 < r < 150 and b > 250 and g == r,
    })


def encode(text):
    table = {"−": "-", "≤": "<="}
    return list("".join(table.get(char, char) for char in text).encode("cp1252"))


def text(ctx):
    document = pypdfium2.PdfDocument(pdf_bytes(ctx))
    extracted = "\n".join(document[index].get_textpage().get_text_range() for index in range(len(document)))
    return Outcome({
        "plain": encode("·²°"),
        "transliterated": encode("−5 ≤ ü"),
        "text": {"label": "1,80 m · 2,5 m² 20 °C -5 <= ü" in extracted, "middle": "Mitte" in extracted, "end": "Ende" in extracted},
    })


def widths(ctx):
    return Outcome([round(stringWidth(sample, "Helvetica-Bold" if bold else "Helvetica", 1000) * 1e6) / 1e6 for sample, bold in raw(ctx)["samples"]])


def deterministic(ctx):
    data = raw(ctx)
    first, again = (hashlib.sha256(base64.b64decode(data[key])).hexdigest() for key in ("first", "again"))
    with pikepdf.open(io.BytesIO(base64.b64decode(data["two"]))) as pdf:
        count = len(pdf.pages)
    return Outcome({"identical": first == again, "progress": [done * 10 + count for done in range(1, count + 1)], "cancelled": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("structure-and-boxes", structure)
        .oracle("raster-size", render)
        .oracle("winansi-text", text)
        .oracle("helvetica-widths", widths)
        .oracle("deterministic-progress-cancel", deterministic)
    )
