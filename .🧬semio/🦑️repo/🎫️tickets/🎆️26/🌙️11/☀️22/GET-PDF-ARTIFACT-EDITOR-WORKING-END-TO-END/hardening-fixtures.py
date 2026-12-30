#!/usr/bin/env python3
"""Writes the hardening fixtures. Encoders and checkers are third party: zlib, base64 and Pillow (libtiff LZW and Group 4)."""
import base64, io, json, pathlib, struct, sys, zlib
from PIL import Image, ImageDraw

Image.MAX_IMAGE_PIXELS = None
BASE = pathlib.Path(sys.argv[1])

def strip(image, compression):
    out = io.BytesIO()
    image.save(out, "TIFF", compression=compression, tiffinfo={278: image.height, 317: 1} if compression == "tiff_lzw" else {278: image.height})
    opened = Image.open(io.BytesIO(out.getvalue()))
    (offset,), (length,) = opened.tag_v2[273], opened.tag_v2[279]
    return out.getvalue()[offset:offset + length], opened.tag_v2.get(262)

def tiff(data, width, height, photometric):
    entries = [(256, 4, width), (257, 4, height), (258, 3, 1), (259, 3, 4), (262, 3, photometric), (273, 4, 0), (278, 4, height), (279, 4, len(data))]
    start = 8 + 2 + 12 * len(entries) + 4
    body = b"II*\0" + struct.pack("<IH", 8, len(entries))
    for tag, kind, value in entries:
        body += struct.pack("<HHII", tag, kind, 1, start if tag == 273 else value)
    return body + struct.pack("<I", 0) + data

def fax(width, height, black):
    """Group 4 bytes whose black runs are `black`, verified by libtiff."""
    image = Image.new("1", (width, height), 1)
    draw = ImageDraw.Draw(image)
    for x, y, w, h in black:
        draw.rectangle([x, y, x + w - 1, y + h - 1], fill=0)
    return encoded_fax(image)

def encoded_fax(image):
    """Group 4 bytes of a bi-level image with white runs for its white pixels, verified by libtiff."""
    width, height = image.size
    for candidate in (image, image.convert("L").point(lambda value: 255 - value).convert("1", dither=Image.Dither.NONE)):
        data, photometric = strip(candidate, "group4")
        read = Image.open(io.BytesIO(tiff(data, width, height, 0))).convert("1")
        if read.tobytes() == image.tobytes():
            return data
    raise SystemExit("libtiff did not reproduce the fax image")

def stream_cases():
    zeros = bytes(65536)
    a_row = bytes([2]) + bytes(64)
    lzw, _ = strip(Image.new("L", (256, 256), 0), "tiff_lzw")
    assert lzw[:1] == b"\x80"
    run = bytes([129, 0]) * 512 + bytes([128])
    cases = [
        ("flate", ["FlateDecode"], zlib.compress(zeros, 9), {}, 65536),
        ("flate-predicted", ["FlateDecode"], zlib.compress(a_row * 1024, 9), {"Predictor": 12, "Columns": 64}, 65536),
        ("lzw", ["LZWDecode"], lzw, {}, 65536),
        ("run-length", ["RunLengthDecode"], run, {}, 65536),
        ("ascii85", ["ASCII85Decode"], base64.a85encode(zeros) + b"~>", {}, 65536),
        ("flate-then-run-length", ["FlateDecode", "RunLengthDecode"], zlib.compress(run, 9), {}, 65536),
    ]
    return [{"name": n, "filters": f, "dataHex": d.hex(), "parameters": p, "plainLength": length, "plainByte": 0} for n, f, d, p, length in cases]

def segment(number, kind, data, referred=()):
    return struct.pack(">IBB", number, kind, len(referred) << 5) + bytes(referred) + bytes([1]) + struct.pack(">I", len(data)) + data

def page(width, height):
    return segment(0, 48, struct.pack(">IIIIBH", width, height, 0, 0, 0, 0))

def region(width, height, x, y, data):
    return struct.pack(">IIIIB", width, height, x, y, 0) + bytes([1]) + data

def jbig2_cases():
    stripes = [(8, 4, 16, 8), (40, 0, 8, 32)]
    small = page(64, 32) + segment(1, 38, region(64, 32, 0, 0, fax(64, 32, stripes)))
    grown = page(64, 0xFFFFFFFF) + segment(1, 38, region(64, 8, 0, 24, fax(64, 8, [(0, 0, 64, 8)])))
    large = page(9920, 14030) + segment(1, 38, region(9920, 14030, 0, 0, fax(9920, 14030, [(100, 100, 400, 200)])))
    halftone = struct.pack(">IIIIB", 8, 8, 0, 0, 0) + bytes([1]) + struct.pack(">IIIIHH", 16384, 16384, 0, 0, 256, 0) + b"\x80"
    pattern = bytes([1, 1, 1]) + struct.pack(">I", 1) + fax(2, 1, [])
    table = bytes([0b01110000]) + struct.pack(">ii", 0, 100) + bytes([0b10100000, 0])
    references = struct.pack(">IBI", 1, 0, 0xFFFFFFFF) + bytes(8)
    return [
        {"name": "striped page", "dataHex": small.hex(), "width": 64, "height": 32, "black": stripes},
        {"name": "page of unknown height grows to its region", "dataHex": grown.hex(), "width": 64, "height": 32, "black": [(0, 24, 64, 8)]},
        {"name": "A4 at 1200 dpi in one region", "dataHex": large.hex(), "width": 9920, "height": 14030, "black": [(100, 100, 400, 200)]},
        {"name": "region far below a page of unknown height", "dataHex": (page(1000, 0xFFFFFFFF) + segment(1, 38, region(1, 1, 0, 0xFFFFFFF0, b"\x80"))).hex(), "refusal": "tooLarge"},
        {"name": "page one row past the pixel limit", "dataHex": page(16384, 16385).hex(), "refusal": "tooLarge"},
        {"name": "region past the budget of the whole stream", "dataHex": (page(16384, 16384) + segment(1, 38, region(16384, 8193, 0, 0, b"\x80"))).hex(), "refusal": "tooLarge"},
        {"name": "halftone grid", "dataHex": (page(8, 8) + segment(1, 16, pattern) + segment(2, 22, halftone, (1,))).hex(), "refusal": "tooLarge"},
        {"name": "referred segment count past the stream", "dataHex": references.hex(), "refusal": "malformed"},
        {"name": "Huffman table range of 64 bits", "dataHex": (page(8, 8) + segment(1, 53, table)).hex(), "refusal": "malformed"},
    ]

def ccitt_cases():
    scan = [(0, 0, 1728, 3), (100, 50, 300, 900), (1000, 1200, 700, 999)]
    edge = [(0, 16383, 16384, 1)]
    return [
        {"name": "A4 fax page", "columns": 1728, "rows": 2200, "dataHex": fax(1728, 2200, scan).hex(), "black": scan},
        {"name": "rows at the pixel limit", "columns": 16384, "rows": 16384, "dataHex": fax(16384, 16384, edge).hex(), "black": edge},
        {"name": "A0 drawing at 600 dpi", "columns": 19866, "rows": 28087, "dataHex": blank(19866, 28087), "black": []},
        {"name": "rows one past the packed limit", "columns": 16384, "rows": 65537, "dataHex": "ff", "refusal": "tooLarge"},
        {"name": "widest row and a million rows from no data", "columns": 4294967295, "rows": 1000000, "dataHex": "", "refusal": "tooLarge"},
        {"name": "one bit per row without /Rows", "columns": 1048576, "rows": 0, "dataHex": "ff" * 200, "refusal": "tooLarge"},
    ]

def blank(width, height):
    """An all-white Group 4 image is one vertical-mode bit a row; verified by libtiff."""
    data = bytes([0xFF]) * ((height + 7) // 8)
    assert Image.open(io.BytesIO(tiff(data, width, height, 0))).getextrema() == (255, 255)
    return data.hex()

def reductions():
    """Ink counts per block from Pillow's area reduction of the drawn image."""
    width, height = 211, 141
    drawings = [("horizontal line", [0, 71, 210, 71]), ("vertical line", [103, 0, 103, 140]), ("diagonal line", [0, 0, 140, 140]), ("solid blocks", None)]
    cases = []
    for name, line in drawings:
        image = Image.new("1", (width, height), 1)
        draw = ImageDraw.Draw(image)
        if line:
            draw.line(line, fill=0, width=1)
        else:
            for x, y, w, h in [(3, 5, 40, 33), (100, 60, 111, 81), (50, 0, 1, 141)]:
                draw.rectangle([x, y, x + w - 1, y + h - 1], fill=0)
        data = encoded_fax(image)
        ink = image.convert("L").point(lambda value: 255 if value == 0 else 0).convert("F")
        for step in (2, 5, 14):
            means = list(ink.reduce(step).getdata())
            across = -(-width // step)
            counts = []
            for index, mean in enumerate(means):
                x, y = index % across, index // across
                area = min(step, width - x * step) * min(step, height - y * step)
                count = round(mean / 255 * area)
                if count:
                    counts.append([index, count])
            cases.append({"name": name, "columns": width, "rows": height, "step": step, "line": line, "dataHex": data.hex(), "counts": counts})
    return cases

def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=1) + "\n")

parameters = [
    {"name": "Rows", "value": 4294967295, "accepted": True},
    {"name": "Rows", "value": 4294967297, "accepted": False},
    {"name": "Columns", "value": 4294967297, "accepted": False},
    {"name": "K", "value": 2147483647, "accepted": True},
    {"name": "K", "value": 4294967295, "accepted": False},
    {"name": "DamagedRowsBeforeError", "value": 4294967296, "accepted": False},
]
predictors = [
    {"name": "Columns", "value": 4294967295, "accepted": True},
    {"name": "Columns", "value": 4294967297, "accepted": False},
    {"name": "Colors", "value": 4294967297, "accepted": False},
    {"name": "BitsPerComponent", "value": 4294967304, "accepted": False},
    {"name": "Predictor", "value": 4294967297, "accepted": False},
]
tests = BASE / "🔨️modules/🗜️filters/🧪️tests/🛡️budgets"
write(tests / "🔣️.json", {"streams": stream_cases(), "ccittParameters": parameters, "predictorParameters": predictors, "ccitt": ccitt_cases(), "reductions": reductions(), "jbig2": jbig2_cases()})

font = "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /F /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 7 0 R /W {W} >>"
write(BASE / "🚪️io/📤️export/🪡️graft/🧪️tests/🛡️robustness/🔣️.json", {
    "unresolvedTargets": {
        "objects": [
            "<< /Type /Catalog /Pages 2 0 R /Outlines 6 0 R /OpenAction [7 0 R /Fit] /Names << /Dests << /Names [(chapter) [7 0 R /Fit]] >> >> >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Annots [4 0 R 5 0 R] >>",
            "<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /A << /S /GoTo /D [7 0 R /Fit] >> >>",
            "<< /Type /Annot /Subtype /Link /Rect [20 0 30 10] /Dest [7 0 R /Fit] >>",
            "<< /Type /Outlines /First 8 0 R /Last 8 0 R /Count 1 >>",
            "<< /Type /NotAPage >>",
            "<< /Title (Lost) /Parent 6 0 R /Dest [7 0 R /Fit] >>",
        ],
    },
    "cidWidths": {
        "objects": [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << /Font << /F1 4 0 R >> >> >>",
            "<< /Type /Font /Subtype /Type0 /BaseFont /F /Encoding /Identity-H /DescendantFonts [5 0 R] >>",
            font,
            "[700 800]",
            "<< /Type /FontDescriptor /FontName /F /Flags 4 >>",
        ],
        "cases": [
            {"name": "every CID once", "array": "[0 65535 500]", "typedEntries": 65536},
            {"name": "every CID twice", "array": "[0 65535 500 0 65535 600]", "typedEntries": 131072},
            {"name": "one entry past the limit", "array": "[0 65535 500 0 65535 600 0 0 700]", "typedEntries": 0},
            {"name": "eight thousand full runs", "run": "0 65535 500", "repeat": 8000, "typedEntries": 0},
            {"name": "shared array past the limit", "array": "[0 65535 500 0 65535 600 0 6 0 R]", "typedEntries": 0},
        ],
    },
    "danglingResources": {
        "objects": [
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << /XObject 99 0 R >> /Contents 4 0 R >>",
            "<< /Length 9 >>\nstream\nq /Im0 Do\nendstream",
        ],
    },
})
print("fixtures written")
