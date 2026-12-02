"""🧾️ Third-party oracle (pymupdf and pypdf) for the PDFs saved by the content and page action sweep.

Usage: `uv run --offline --with pymupdf==1.26.7 --with pypdf python -I oracle-content.py <check> <pdf> [args]` where check is `rail`, `inline`, `pages`, `extra` or `dump`.
"""
import json
import pathlib
import re
import sys

import pymupdf
import pypdf


def xref_offsets(path):
    data = pathlib.Path(path).read_bytes()
    assert data.startswith(b"%PDF-") and data.rstrip().endswith(b"%%EOF"), path
    for table in re.finditer(rb"xref\r?\n((?:\d+ \d+\r?\n(?:\d{10} \d{5} [nf][ \r\n]{2})+)+)trailer", data):
        for sub in re.finditer(rb"(\d+) (\d+)\r?\n((?:\d{10} \d{5} [nf][ \r\n]{2})+)", table.group(1)):
            for index, entry in enumerate(re.findall(rb"(\d{10}) \d{5} ([nf])", sub.group(3))):
                if entry[1] == b"n":
                    number = int(sub.group(1)) + index
                    assert re.match(rb"%d \d+ obj" % number, data[int(entry[0]):]), (path, number, int(entry[0]))


def read(path):
    xref_offsets(path)
    mu = pymupdf.open(path)
    py = pypdf.PdfReader(path)
    assert mu.page_count == len(py.pages) > 0, (mu.page_count, len(py.pages))
    for index, page in enumerate(py.pages):
        page.extract_text()
        pixmap = mu[index].get_pixmap()
        assert pixmap.width > 0 and pixmap.height > 0
    return mu, py


def dump(path):
    mu, py = read(path)
    for page in mu:
        print("page", page.number, page.rect, "rot", page.rotation, "crop", page.cropbox)
        print(" text", repr(page.get_text()))
        for drawing in page.get_drawings():
            print(" drawing", drawing.get("type"), drawing.get("fill"), drawing.get("color"), drawing.get("width"), drawing["rect"])
        print(" fonts", page.get_fonts())
        print(" images", page.get_images(), page.get_image_info())
        for block in page.get_text("dict")["blocks"]:
            for line in block.get("lines", []):
                for span in line["spans"]:
                    print(" span", span["text"], span["font"], round(span["size"], 2), [round(v) for v in span["bbox"]])
    print("labels", mu.get_page_labels())


def near(a, b, tolerance=1.5):
    return all(abs(x - y) <= tolerance for x, y in zip(a, b))


def spans(page):
    return [span for block in page.get_text("dict")["blocks"] for line in block.get("lines", []) for span in line["spans"]]


def rail(path):
    mu, py = read(path)
    assert mu.page_count == 2
    one = mu[0]
    by_text = {span["text"]: span for span in spans(one)}
    assert set(by_text) == {"Rich Edited", "Second font Times", "Alpha Marker"}, set(by_text)
    assert near(by_text["Alpha Marker"]["origin"], (300, 792 - 600)), by_text["Alpha Marker"]["origin"]
    assert by_text["Alpha Marker"]["size"] == 14
    assert by_text["Rich Edited"]["size"] == 30, by_text["Rich Edited"]["size"]
    assert by_text["Second font Times"]["font"] == "Courier", by_text["Second font Times"]["font"]
    assert near(by_text["Second font Times"]["origin"], (200, 792 - 400)), by_text["Second font Times"]["origin"]
    drawings = one.get_drawings()
    cyan = [d for d in drawings if d.get("fill") == (0.0, 1.0, 1.0)]
    assert len(cyan) == 1 and near(tuple(cyan[0]["rect"]), (72, 792 - 550, 372, 792 - 500)), cyan
    green_line = [d for d in drawings if d.get("color") == (0.0, 0.5, 0.0)]
    assert len(green_line) == 1 and green_line[0]["width"] == 5, green_line
    green = [d for d in drawings if d.get("fill") == (0.0, 1.0, 0.0)]
    assert len(green) == 1 and near(tuple(green[0]["rect"]), (300, 792 - 150, 400, 792 - 100)), green
    assert not [d for d in drawings if d.get("color") == (1.0, 0.0, 1.0)], "deleted magenta line is still drawn"
    assert not [d for d in drawings if d.get("fill") == (1.0, 0.0, 0.0)], "recoloured rectangle is still red"
    info = one.get_image_info()
    assert len(info) == 1 and (info[0]["width"], info[0]["height"]) == (2, 2), info
    pix = pymupdf.Pixmap(mu, one.get_images()[0][0])
    samples = list(pix.samples)
    assert samples[:12] == [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 0], samples[:12]
    assert "Page two body" in mu[1].get_text()
    print("ok rail: 2 pages, text/size/font/position, fill, stroke, rectangle, deleted line, 2x2 image samples")


def inline(path):
    mu, py = read(path)
    one = mu[0]
    by_text = {span["text"]: span for span in spans(one)}
    assert set(by_text) == {"Inline Title", "Second font Times"}, set(by_text)
    title = by_text["Inline Title"]
    assert title["font"] == "Times-Roman" and title["size"] == 26, (title["font"], title["size"])
    assert near(title["origin"], (150, 792 - 680)), title["origin"]
    assert abs(title["color"] - 0xFF0000) == 0, hex(title["color"])
    drawings = one.get_drawings()
    yellow = [d for d in drawings if d.get("fill") == (1.0, 1.0, 0.0)]
    assert len(yellow) == 1 and near(tuple(yellow[0]["rect"]), (90, 792 - 600, 240, 792 - 520)), yellow
    assert not [d for d in drawings if d.get("color") == (0.0, 0.0, 1.0)], "deleted blue line is still drawn"
    info = one.get_image_info()
    assert len(info) == 1 and near((info[0]["bbox"][2] - info[0]["bbox"][0], info[0]["bbox"][3] - info[0]["bbox"][1]), (100, 60)), info
    print("ok inline: text, font, size, colour, position, rectangle geometry and colour, deleted line, image size")


def structure(path):
    mu, py = read(path)
    assert mu.page_count == 2, mu.page_count
    assert "Page two body" in mu[0].get_text() and near(tuple(mu[0].rect), (0, 0, 612, 792)), (mu[0].get_text(), mu[0].rect)
    assert mu[1].get_text().strip() == "" and near(tuple(mu[1].rect), (0, 0, 300, 300)), (mu[1].get_text(), mu[1].rect)
    assert "Rich Fixture" not in "".join(page.get_text() for page in mu), "the replaced page still carries its text"
    print("ok structure: insert, remove, move and blank replace give 2 pages [two-body, blank 300x300]")


def structure_de(path):
    mu, py = read(path)
    assert mu.page_count == 2, mu.page_count
    assert "Page two body" in mu[0].get_text() and "Rich Fixture Helvetica" in mu[1].get_text(), (mu[0].get_text(), mu[1].get_text())
    print("ok structure-de: insert, remove and move left 2 pages in the order [two-body, rich]")


def structure_stage(path, expected):
    mu, py = read(path)
    kinds = expected.split(",")
    assert kinds and all(kind in ("rich", "two", "blank") for kind in kinds), kinds
    assert mu.page_count == len(py.pages) == len(kinds)
    for index, kind in enumerate(kinds):
        for text in (mu[index].get_text(), py.pages[index].extract_text()):
            assert ("Rich Fixture Helvetica" in text) == (kind == "rich"), (index, kind, text)
            assert ("Page two body" in text) == (kind == "two"), (index, kind, text)
            if kind == "blank":
                assert not text.strip(), (index, text)
        if kind == "blank":
            assert near(tuple(mu[index].rect), (0, 0, 300, 300)), mu[index].rect
            assert [round(float(value)) for value in py.pages[index].mediabox] == [0, 0, 300, 300]
    print(f"both readers confirmed page order {expected}")


def props(path, mode="full"):
    mu, py = read(path)
    one = py.pages[0]
    assert mu.page_count == 2
    if True:
        assert int(one["/Rotate"]) == 90 and mu[0].rotation == 90
        assert [round(float(v)) for v in one.mediabox] == [0, 0, 595, 842], one.mediabox
        assert [round(float(v)) for v in one.cropbox] == [36, 36, 536, 736], one.cropbox
        assert float(one["/UserUnit"]) == 2.0, one.get("/UserUnit")
        assert [round(float(v)) for v in one["/TrimBox"]] == [10, 10, 500, 700], one.get("/TrimBox")
        assert py.page_labels[0] == "pg-5", py.page_labels
        assert mu.get_page_labels()[0]["prefix"] == "pg-" and mu.get_page_labels()[0]["firstpagenum"] == 5, mu.get_page_labels()
        if mode == "visible":
            assert "/Trans" not in one and "/Group" not in one and "/MyKey" not in one, sorted(one.keys())
            print("ok props visible: rotate 90, media, crop, user unit, trim, label; no Trans, Group or MyKey")
            return
        trans = one["/Trans"]
        direction, duration = (270, 5) if mode == "revised" else (90, 3)
        assert trans["/S"] == "/Fly" and trans["/Di"] == direction and not isinstance(trans["/Di"], str), trans
        assert float(one["/Dur"]) == duration, one.get("/Dur")
        assert mu.xref_get_key(mu[0].xref, "Trans/Di") == ("int", str(direction))
        assert float(mu.xref_get_key(mu[0].xref, "Dur")[1]) == duration
        assert one["/Group"]["/CS"] == "/DeviceRGB" and one["/Group"]["/S"] == "/Transparency", one["/Group"]
        assert str(one["/MyKey"]) == "/Hello" or str(one["/MyKey"]) == "Hello", one.get("/MyKey")
        print(f"ok props: rotate 90, media 595x842, crop, user unit 2, trim box, Trans Fly Di {direction}, Dur {duration}, Group, MyKey, page label pg-5")


def props_de(path):
    mu, py = read(path)
    assert mu.page_count == 2
    assert "Page two body" in mu[0].get_text() and "Rich Fixture Helvetica" in mu[1].get_text(), (mu[0].get_text(), mu[1].get_text())
    assert "Grüße Äöü" in mu[1].get_text(), mu[1].get_text()
    assert int(py.pages[1]["/Rotate"]) == 90 or int(py.pages[0].get("/Rotate", 0)) == 90, [p.get("/Rotate") for p in py.pages]
    print("ok props-de: German text round-trips, rotation 90 present, pages moved")


def images(path, state="replaced"):
    mu, py = read(path)
    page = mu[0]
    selected_size = (8, 8) if state == "original" else (10, 5)
    expected_sizes = sorted([(6, 4), selected_size])
    info = page.get_image_info()
    sizes = sorted((item["width"], item["height"]) for item in info)
    assert sizes == expected_sizes, sizes
    inserted = next(item for item in info if (item["width"], item["height"]) == (6, 4))
    selected = next(item for item in info if (item["width"], item["height"]) == selected_size)
    assert near(inserted["bbox"], (300, 412, 420, 492)), inserted["bbox"]
    assert near(selected["bbox"], (400, 150, 480, 230)), selected["bbox"]

    pdf_page = py.pages[0]
    resources = pdf_page["/Resources"]["/XObject"].get_object()
    painted = [resources[operands[0]].get_object() for operands, operator in pdf_page.get_contents().operations if operator == b"Do"]
    sizes_pypdf = sorted((obj["/Width"], obj["/Height"]) for obj in painted if obj.get("/Subtype") == "/Image")
    assert sizes_pypdf == expected_sizes, sizes_pypdf

    sampled = page.get_pixmap(clip=(439, 189, 441, 191), alpha=False).pixel(0, 0)
    assert sampled[0] < 32 and (sampled[2] > 210 if state == "original" else sampled[1] > 210 and sampled[2] < 32), sampled
    print(f"ok images: both readers found {expected_sizes}, with both placements and selected {state} color verified")


def merged_pages(path, source):
    mu, py = read(path)
    original, source_py = read(source)
    assert mu.page_count == len(py.pages) == 3
    assert not mu[1].get_text().strip() and list(mu[1].rect)[2:] == [300, 300]
    for index in (0, 2):
        assert py.pages[index].extract_text() == source_py.pages[1].extract_text()
        assert mu[index].get_text() == original[1].get_text()
        assert mu[index].rect == original[1].rect
        assert mu[index].get_pixmap().samples == original[1].get_pixmap().samples
    print("ok source page text, dimensions and pixels at both positions")


def page_transfer(path, route):
    mu, py = read(path)
    assert mu.page_count == len(py.pages) == 3
    text = [p.get_text() for p in mu]
    if route == "picker":
        assert list(mu[0].rect)[2:] == list(mu[2].rect)[2:] == [595, 842]
        assert not text[0].strip() and "Page two body" in text[1] and not text[2].strip(), text
    else:
        assert "Rich Fixture Helvetica" in text[0] and not text[1].strip() and "Page two body" in text[2], text
        assert list(mu[1].rect)[2:] == [300, 300]
    print("ok three pages and ordered source content", route)


def extract(path):
    mu, py = read(path)
    assert mu.page_count == len(py.pages) == 1 and list(mu[0].rect)[2:] == [595, 842] and not mu[0].get_text().strip()
    print("ok extract: 1 page, text", repr(mu[0].get_text()[:40]))


def clipboard(path, marker, source):
    mu, py = read(path)
    original, original_py = read(source)
    assert mu.page_count == original.page_count

    def marker_spans(document):
        found = []
        for page in document:
            for span in page.get_texttrace():
                chars = span["chars"]
                text = "".join(chr(char[0]) for char in chars)
                for match in re.finditer(re.escape(marker), text):
                    positions = tuple(tuple(round(axis, 3) for axis in char[2]) for char in chars[match.start():match.end()])
                    found.append((page.number, span["font"], span["size"], span["color"], positions))
        return found

    expected = marker_spans(original)
    assert len(expected) == 1, expected
    assert marker_spans(mu) == expected * 2, marker_spans(mu)
    text = "\n".join(page.extract_text() for page in py.pages)
    assert text.count(marker) == 2, text
    for before, after in zip(original_py.pages, py.pages):
        assert before.extract_text().replace(marker, "").split() == after.extract_text().replace(marker, "").split()

    def drawings(page):
        return [{key: value for key, value in item.items() if key != "seqno"} for item in page.get_drawings()]

    def images(page):
        return [(image["bbox"], image["width"], image["height"]) for image in page.get_image_info()]

    for before, after in zip(original, mu):
        assert before.rect == after.rect and before.rotation == after.rotation
        assert drawings(before) == drawings(after)
        assert images(before) == images(after)
    print("ok clipboard: both text objects keep their original glyph positions and style, and other page content is preserved")


def rectangle_operators(page):
    transforms = []
    matrix = pymupdf.Matrix(1, 1)
    result = []
    for operands, operator in page.get_contents().operations:
        if operator == b"q":
            transforms.append(pymupdf.Matrix(matrix))
        elif operator == b"Q":
            matrix = transforms.pop()
        elif operator == b"cm":
            matrix = pymupdf.Matrix(*(float(value) for value in operands)) * matrix
        elif operator == b"re":
            x, y, width, height = map(float, operands)
            result.append(tuple(pymupdf.Rect(x, y, x + width, y + height) * matrix))
    return result


def clipboard_rectangle(path, source):
    saved, saved_py = read(path)
    original, original_py = read(source)
    assert len(saved) == len(original)
    original_rect, pasted_rect = [
        pymupdf.Rect(*bounds) for bounds in [(72, 150, 272, 250), (350, 332, 550, 432)]
    ]
    drawn = [item for item in saved[0].get_drawings() if item["fill"] == (1.0, 0.0, 0.0)]
    assert sorted(tuple(item["rect"]) for item in drawn) == [tuple(original_rect), tuple(pasted_rect)], drawn
    assert all(item["color"] == (0.0, 0.0, 0.0) and item["width"] == 2 for item in drawn), drawn

    original_ops = rectangle_operators(original_py.pages[0])
    assert rectangle_operators(saved_py.pages[0]) == original_ops + [(350.0, 360.0, 550.0, 460.0)]
    padding = (-3, -3, 3, 3)
    source_clip = original_rect + padding
    pasted_clip = pasted_rect + padding
    for scale in (1, 2):
        matrix = pymupdf.Matrix(scale, scale)
        reference = original[0].get_pixmap(matrix=matrix, clip=source_clip).samples
        assert saved[0].get_pixmap(matrix=matrix, clip=source_clip).samples == reference
        assert saved[0].get_pixmap(matrix=matrix, clip=pasted_clip).samples == reference
        for rect in [(0, 0, 612, pasted_clip.y0), (0, pasted_clip.y1, 612, 792),
                     (0, pasted_clip.y0, pasted_clip.x0, pasted_clip.y1), (pasted_clip.x1, pasted_clip.y0, 612, pasted_clip.y1)]:
            assert saved[0].get_pixmap(matrix=matrix, clip=rect).samples == original[0].get_pixmap(matrix=matrix, clip=rect).samples
        for index in range(1, len(saved)):
            assert saved[index].get_pixmap(matrix=matrix).samples == original[index].get_pixmap(matrix=matrix).samples
    for before, after in zip(original_py.pages, saved_py.pages):
        assert before.extract_text() == after.extract_text()
    print("ok clipboard rectangle: top-right placement and pixel-exact fill/stroke at two scales, with all other regions unchanged")


CLIPBOARD_ANCHORS = {
    "original": (120, 160), "centroid": (110, 107.5), "middle": (107.5, 115),
    "bottom-left": (125, 160), "bottom-right": (90, 160),
    "top-left": (125, 70), "top-right": (90, 70),
}


def clipboard_anchor(path, name):
    mu, py = read(path)
    x, y = CLIPBOARD_ANCHORS[name]
    expected = [(10, 20, 40, 60), (5, 100, 25, 110), (x, y, x + 30, y + 40), (x - 5, y + 80, x + 15, y + 90)]
    assert rectangle_operators(py.pages[0]) == expected, name
    height = mu[0].rect.height
    visible = [tuple(item["rect"]) for item in mu[0].get_drawings()]
    assert visible == [(l, height - t, r, height - b) for l, b, r, t in expected], (name, visible)
    print(f"ok clipboard anchor {name}: both readers confirm the two originals and their translated copies")


def clipboard_anchors(directory):
    for name in CLIPBOARD_ANCHORS:
        clipboard_anchor(pathlib.Path(directory) / f"{name}.pdf", name)
    print("ok clipboard anchors: both readers confirm the two originals and their translated copies for all seven anchors")


def live_export(path, *markers):
    assert markers and len(set(markers)) == len(markers)
    mu, py = read(path)
    page = mu[0]
    pypdf_text, pymupdf_text = py.pages[0].extract_text(), page.get_text()
    for marker in markers:
        assert pypdf_text.count(marker) == 1 and pymupdf_text.count(marker) == 1, marker
        matches = page.search_for(marker)
        assert len(matches) == 1 and page.rect.contains(matches[0]), marker
        pixels = page.get_pixmap(clip=matches[0], colorspace=pymupdf.csGRAY).samples
        assert pixels and min(pixels) < 128 and max(pixels) > 230, marker
    print(f"ok live export: {len(markers)} distinct text markers each occur once and render inside the page")


CHECKS = {"merged-pages": merged_pages, "page-transfer": page_transfer, "clipboard": clipboard, "clipboard-rectangle": clipboard_rectangle, "clipboard-anchor": clipboard_anchor, "clipboard-anchors": clipboard_anchors, "live-export": live_export, "dump": dump, "rail": rail, "inline": inline, "structure": structure, "structure-de": structure_de, "structure-stage": structure_stage, "props": props, "props-de": props_de, "images": images, "extract": extract}
if __name__ == "__main__":
    CHECKS[sys.argv[1]](*sys.argv[2:])
