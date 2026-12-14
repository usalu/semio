"""🔤️ Oracle of caption fit: PyMuPDF measures every character in its built-in Helvetica (`helv`) and Helvetica-Bold (`hebo`), or in the Anta files of the repo (the face the SVG writer names first; the first of the four subsets that has the glyph), and sums the advances (whole-string measuring drops accented letters).

@see https://pymupdf.readthedocs.io/en/latest/font.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import pymupdf as fitz
from decimal import ROUND_HALF_UP, Decimal

from semio_repo_test import Adapter, Outcome

def half_up(value, places):
    """🔤️ Rounds half up like the subject's `Math.round`, so an exact tie such as 6.5625 reads 6.563 on both sides (Python's `round` breaks ties to even)."""
    return float(Decimal(repr(float(value))).quantize(Decimal(1).scaleb(-places), rounding=ROUND_HALF_UP))


CASE = Path(__file__).resolve().parent
SUBSETS = ["🏛️latin", "➕️latin-ext", "🧮️math", "🔣️symbols"]
FIXTURE = json.loads((CASE / "🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))
SYMBOLS = ["–", "—", "‘", "’", "„", "“", "”", "…", "−", "≈", "€", "•"]
GERMAN = ["Wandhängender Brennwert-Gaskessel", "Größe in °C · Draufsicht µ", "Schnitt A-A · Dunkle Strichzeichnung", "Außenwand überdämmt"]
ANTA_STRINGS = ["Wandhängender Brennwert-Gaskessel", "1:50 · Draufsicht · 12,5 kPa", "Größe in °C · Schnitt A-A µ ± ×", "0123456789 11:11 00:00", "Außenwand überdämmt"]


def anta_fonts(ctx):
    base = Path(ctx.repo_root) / "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/🚀️anta"
    return [fitz.Font(fontfile=str(base / subset / "📖️regular/🔤️outline.ttf")) for subset in SUBSETS]


def advance(fonts, char, size):
    for font in fonts:
        if font.has_glyph(ord(char)):
            return font.text_length(char, fontsize=size)
    return size


def anta_width(fonts, text, size):
    return sum(advance(fonts, char, size) for char in text)


def helvetica_width(text, size, bold):
    return sum(fitz.get_text_length(char, fontname="hebo" if bold else "helv", fontsize=size) for char in text)


def both(strings):
    return [(text, bold) for text in strings for bold in (False, True)]


def helvetica_widths(ctx):
    ascii_ = [chr(32 + i) for i in range(95)]
    return Outcome([half_up(helvetica_width(text, 10, bold), 3) for text, bold in both(ascii_ + GERMAN)])


def anta_widths(ctx):
    fonts = anta_fonts(ctx)
    strings = [chr(32 + i) for i in range(95)] + [chr(160 + i) for i in range(96)] + SYMBOLS + ANTA_STRINGS
    return Outcome([half_up(anta_width(fonts, text, 10), 3) for text, _ in both(strings)])


def anta_face(ctx):
    fonts = anta_fonts(ctx)
    return Outcome({"families": ["Anta"], "antaWider": anta_width(fonts, "2000", 10) > helvetica_width("2000", 10, False)})


def scene_text(ctx):
    fonts = anta_fonts(ctx)
    outside = []
    for entry in FIXTURE["scene"]:
        width = anta_width(fonts, entry["text"]["text"], entry["text"]["size"])
        left = entry["x"] if entry["anchor"] == "start" else entry["x"] - width if entry["anchor"] == "end" else entry["x"] - width / 2
        if left < -1e-6 or left + width > entry["width"] + 1e-6:
            outside.append(entry["name"])
    return Outcome({"drawn": FIXTURE["drawn"] >= 12, "outside": outside})


def explanation_boxes(ctx):
    fonts = anta_fonts(ctx)
    overflow = [entry["name"] for entry in FIXTURE["boxes"] if " " in entry["text"]["text"] and 2 + anta_width(fonts, entry["text"]["text"], entry["text"]["size"]) > entry["width"] - 2 + 1e-6]
    return Outcome({"enough": len(FIXTURE["boxes"]) > 20, "overflow": overflow})


def sheet_captions(ctx):
    rows = []
    for row in FIXTURE["captions"]:
        overflow = [line for line in row["lines"] if " " in line and helvetica_width(line, 2.5, False) > row["cell"] * 1.001]
        rows.append({"cell": row["cell"], "overflow": overflow, "joined": " ".join(row["lines"]) == FIXTURE["caption"]})
    return Outcome(rows)


def query_titles(ctx):
    asset = json.loads((CASE.parent.parent / "🗂️catalog/🔌️appliances/decentralised-hrv-fan/🔣️.json").read_text(encoding="utf-8"))["asset"]
    title = lambda kind, id_, language: next(entry["title"][language] for entry in asset[kind] if entry["id"] == id_)
    seconds = lambda value, language: f"{value:.2f}".replace(".", "," if language == "de" else ".")
    rows = []
    for kind in ("pose", "clip", "transition"):
        for language in ("en", "de"):
            if kind == "pose":
                caption = title("poses", "supply", language)
            elif kind == "clip":
                caption = f"{title('clips', 'pendulum-cycle', language)} @ {seconds(0.5, language)} s"
            else:
                caption = f"{title('poses', 'off', language)} → {title('poses', 'supply', language)} @ {seconds(0.25, language)} s"
            rows.append({"kind": kind, "language": language, "footers": 1, "caption": caption})
    return Outcome(rows)


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("helvetica-widths", helvetica_widths)
        .oracle("anta-widths", anta_widths)
        .oracle("anta-face", anta_face)
        .oracle("query-titles", query_titles)
        .oracle("scene-text", scene_text)
        .oracle("explanation-boxes", explanation_boxes)
        .oracle("sheet-captions", sheet_captions)
    )
