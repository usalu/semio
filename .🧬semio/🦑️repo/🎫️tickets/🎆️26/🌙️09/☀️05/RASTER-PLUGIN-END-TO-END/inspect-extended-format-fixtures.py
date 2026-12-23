#!/usr/bin/env -S python3 -I
"""Prints the TIFF tags and WebP chunk layout of the decode fixtures."""
import base64, json, pathlib, struct
root = pathlib.Path(__file__).resolve()
while not (root / "node_modules").is_dir():
    root = root.parent
pixels = root / "🧰️framework/🔨️modules/🔲️pixels"
extended = json.loads((root / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-png/🧪️tests/extended-formats.json").read_text())
cases = [c for d in ("🗂️tiff", "🕸️webp") for c in json.loads((pixels / d / "📥️decode/🧪️tests/🧫️fixtures/🔣️.json").read_text())["cases"]] + extended["cases"]
for case in cases:
    data = base64.b64decode(case["base64"])
    if data[:2] in (b"II", b"MM"):
        e = "<" if data[:2] == b"II" else ">"
        at = struct.unpack(e + "I", data[4:8])[0]
        n = struct.unpack(e + "H", data[at:at + 2])[0]
        tags = {}
        for i in range(n):
            tag, kind, count = struct.unpack(e + "HHI", data[at + 2 + i * 12:at + 10 + i * 12])
            raw = data[at + 10 + i * 12:at + 14 + i * 12]
            tags[tag] = (count, struct.unpack(e + ("H" if kind == 3 else "I"), raw[:2 if kind == 3 else 4])[0])
        nxt = struct.unpack(e + "I", data[at + 2 + n * 12:at + 6 + n * 12])[0]
        print(case["name"], {t: tags[t] for t in (258, 259, 262, 274, 277, 278, 317, 322, 338) if t in tags}, "next", nxt)
    elif data[:4] == b"RIFF":
        at, chunks = 12, []
        while at + 8 <= len(data):
            code, length = data[at:at + 4], struct.unpack("<I", data[at + 4:at + 8])[0]
            note = ""
            if code == b"ALPH":
                note = f" compression={data[at + 8] & 3} filter={(data[at + 8] >> 2) & 3}"
            if code == b"VP8L":
                first = data[at + 13]
                note = f" transform={(first >> 1) & 3 if first & 1 else None}"
            chunks.append(f"{code.decode()}:{length}{note}")
            at += 8 + length + (length & 1)
        print(case["name"], case["width"], case["height"], chunks)
