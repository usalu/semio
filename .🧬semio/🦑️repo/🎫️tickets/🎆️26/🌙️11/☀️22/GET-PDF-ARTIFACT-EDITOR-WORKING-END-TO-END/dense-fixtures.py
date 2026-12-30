"""🧫️ Fixtures of `sweep-dense.ts`. Each file has two US Letter pages: page 1 carries a red square at 40..120 points from its top left, drawn first, and the dense content below y=150; page 2 carries a green square.

usage: dense-fixtures.py <dir>
"""
import pathlib
import sys

import pymupdf
import pypdf

PATHS = (10_000, 25_000, 50_000)


def base():
    doc = pymupdf.open()
    for color in [(1, 0, 0), (0, 0.8, 0)]:
        page = doc.new_page(width=612, height=792)
        page.draw_rect(pymupdf.Rect(40, 40, 120, 120), color=None, fill=color)
    return doc


def append(doc, content):
    page = doc[0]
    page.clean_contents()
    xref = page.get_contents()[0]
    doc.update_stream(xref, doc.xref_stream(xref) + b"\n" + content)


def paths(count):
    columns = int((count * 530 / 600) ** 0.5) + 1
    rows = -(-count // columns)
    width, height = 530 / columns, 600 / rows
    lines = [b"q 0 0 0 RG 0.3 w"]
    for index in range(count):
        x, y = 40 + (index % columns) * width, 40 + (index // columns) * height
        lines.append(b"%.2f %.2f m %.2f %.2f l S" % (x, y, x + width * 0.7, y + height * 0.7))
    return b"\n".join(lines + [b"Q"])


def characters(total, per_line=500):
    rows = total // per_line
    words = ("plan section elevation detail " * 40)[:per_line]
    lines = [b"BT /helv 1.8 Tf 0 g"]
    for row in range(rows):
        text = words if row < rows - 1 else words[:-9] + " TAILWORD"
        lines.append(b"1 0 0 1 40 %.2f Tm (%s) Tj" % (640 - row * 1.5, text.encode()))
    return b"\n".join(lines + [b"ET"])


def save(doc, path):
    doc.save(str(path), deflate=True)
    print(f"{path.name} {path.stat().st_size} bytes")


def main(folder):
    folder.mkdir(parents=True, exist_ok=True)
    for count in PATHS:
        doc = base()
        append(doc, paths(count))
        save(doc, folder / f"paths-{count}.pdf")
    doc = base()
    for index in range(2):
        doc[index].insert_text((72, 200), f"Bookmarked page {index + 1}", fontsize=24)
    doc.set_toc([[1, f"Bookmark {number}", 1 + number % 2] for number in range(1, 5001)])
    save(doc, folder / "bookmarks-5000.pdf")
    doc = base()
    page = doc[0]
    for number in range(1, 2001):
        note = page.add_text_annot((40 + (number - 1) % 40 * 13, 170 + (number - 1) // 40 * 12), f"Comment {number}")
        note.update()
    save(doc, folder / "comments-2000.pdf")
    doc = base()
    doc[0].insert_text((72, 140), "Dense text", fontsize=10)
    append(doc, characters(200_000))
    save(doc, folder / "text-200000.pdf")
    for path in sorted(folder.glob("*.pdf")):
        reader = pypdf.PdfReader(path)
        assert len(reader.pages) == 2, path
    assert "TAILWORD" in pypdf.PdfReader(folder / "text-200000.pdf").pages[0].extract_text()
    assert len(pypdf.PdfReader(folder / "comments-2000.pdf").pages[0]["/Annots"]) >= 2000
    assert len(pypdf.PdfReader(folder / "bookmarks-5000.pdf").outline) == 5000


main(pathlib.Path(sys.argv[1]))
