"""🗜️ `decode-storage.py <storage.json> ...` decompresses every DEFLATE, zlib, gzip and zstd run at every offset of each stored
value, three levels deep, and reports which values hold each marker in any of the spellings below."""
import base64, json, sys, zlib

MARKS = ["Zebra secret 4711", "Kept line on page one", "Kept page 2", "Zebra"]


def spellings(mark):
    raw = mark.encode()
    return {"utf8": raw, "utf16le": mark.encode("utf-16le"), "utf16be": mark.encode("utf-16be"), "hex": raw.hex().encode(), "HEX": raw.hex().upper().encode(), "base64": base64.b64encode(raw)[:-4]}


def layers(data, depth, seen):
    if data in seen:
        return
    seen.add(data)
    yield data
    if depth == 0:
        return
    for offset in range(len(data)):
        for window in (-15, 15, 31):
            if window != -15 and data[offset:offset + 1] not in (b"\x78", b"\x1f"):
                continue
            inflater = zlib.decompressobj(window)
            try:
                out = inflater.decompress(data[offset:offset + 2_000_000], 4_000_000)
            except zlib.error:
                continue
            if inflater.eof and len(out) > 16:
                yield from layers(out, depth - 1, seen)


arguments = sys.argv[1:]
if arguments[0] == "--file":
    whole = open(arguments[1], "rb").read()
    middle = len(whole) // 6 * 3
    piece = whole[middle:middle + 48]
    MARKS, NEEDLES, arguments = ["file"], {"file": {"raw": piece, "hex": piece.hex().encode(), "HEX": piece.hex().upper().encode(), "base64": base64.b64encode(piece)}}, arguments[2:]
else:
    NEEDLES = {mark: spellings(mark) for mark in MARKS}

for path in arguments:
    found, inflated = {}, 0
    for row in json.load(open(path)):
        data = base64.b64decode(row["base64"])
        where = row["where"].replace("semio.backbone/documents/", "")[:60] + "…" + row["where"][-48:]
        for layer in layers(data, 3, set()):
            inflated += 1
            for mark in MARKS:
                for name, needle in NEEDLES[mark].items():
                    if needle in layer:
                        found.setdefault(mark, set()).add(f"{where} [{name}{'' if layer is data else ', inflated'}]")
    print(path.rsplit('/', 1)[-1], "layers", inflated, json.dumps({mark: sorted(found.get(mark, [])) for mark in MARKS}, ensure_ascii=False, indent=1))
