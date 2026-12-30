"""🧾️ Fixtures and pypdf checks of `sweep-large-edits.ts`.

usage: large-edit-oracle.py fixtures <dir>
     | attached <pdf> <file> | merged <pdf> <pages> | square <pdf> (prints the blue square) | font <pdf> | text <pdf> <marker>
"""
import io
import json
import pathlib
import random
import sys

import pymupdf
import pypdf


def fixtures(folder):
    folder.mkdir(parents=True, exist_ok=True)
    generator = random.Random(11)
    (folder / "attachment-1mb.bin").write_bytes(generator.randbytes(1_000_000))
    doc = pymupdf.open()
    for number in range(5):
        page = doc.new_page(width=612, height=792)
        page.insert_text((72, 100), f"Merged page {number + 1}", fontsize=24)
        pixels = pymupdf.Pixmap(pymupdf.csRGB, 1000, 800, generator.randbytes(1000 * 800 * 3), False)
        page.insert_image(pymupdf.Rect(72, 200, 540, 575), stream=pixels.tobytes("jpeg", jpg_quality=88))
    doc.save(str(folder / "merge-5mb.pdf"), deflate=True)
    doc = pymupdf.open()
    page = doc.new_page(width=612, height=792)
    page.draw_rect(pymupdf.Rect(60, 60, 160, 160), color=None, fill=(0, 0, 1))
    page.clean_contents()
    xref = page.get_contents()[0]
    lines = [b"q 0 0 0 RG 0.3 w"]
    index = 0
    while sum(map(len, lines)) < 200_000:
        x, y = 40 + index % 90 * 5.8, 60 + index // 90 * 6
        lines.append(b"%.2f %.2f m %.2f %.2f l S" % (x, y, x + 4, y + 4))
        index += 1
    doc.update_stream(xref, doc.xref_stream(xref) + b"\n" + b"\n".join(lines + [b"Q"]))
    doc.save(str(folder / "content-200kb.pdf"), deflate=True)
    for name in ["merge-5mb.pdf", "content-200kb.pdf"]:
        print(name, (folder / name).stat().st_size, "bytes")
    print("content stream", len(pypdf.PdfReader(folder / "content-200kb.pdf").pages[0].get_contents().get_data()), "bytes")


def main(command, path, *rest):
    if command == "fixtures":
        return fixtures(pathlib.Path(path))
    reader = pypdf.PdfReader(path)
    if command == "attached":
        wanted = pathlib.Path(rest[0]).read_bytes()
        held = {name: [len(data) for data in contents] for name, contents in reader.attachments.items()}
        assert any(data == wanted for contents in reader.attachments.values() for data in contents), held
    elif command == "merged":
        assert len(reader.pages) == int(rest[0]), len(reader.pages)
        text = " ".join(page.extract_text() for page in reader.pages)
        assert "Merged page 5" in text, "the merged text is missing"
        pictures = [len(image.data) for page in reader.pages for image in page.images]
        assert len(pictures) >= 5 and sum(pictures) > 3_000_000, pictures
    elif command == "square":
        found = [list(drawing["rect"]) for drawing in pymupdf.open(path)[0].get_drawings() if drawing.get("fill") == (0.0, 0.0, 1.0)]
        print(json.dumps([round(value) for value in found[0]] if found else []))
        return
    elif command == "font":
        fonts = {font.get_object()["/BaseFont"]: font.get_object() for font in reader.pages[0]["/Resources"]["/Font"].values()}
        assert any("Courier" in name and "Italic" in name for name in fonts), list(fonts)
        assert "quick" in reader.pages[0].extract_text()
        assert pathlib.Path(path).stat().st_size > 150_000, "no font program of that size is in the file"
    elif command == "text":
        assert rest[0] in reader.pages[0].extract_text(), reader.pages[0].extract_text()[:200]
    else:
        raise SystemExit(f"unknown command {command}")
    print("ok", command)


main(*sys.argv[1:])
