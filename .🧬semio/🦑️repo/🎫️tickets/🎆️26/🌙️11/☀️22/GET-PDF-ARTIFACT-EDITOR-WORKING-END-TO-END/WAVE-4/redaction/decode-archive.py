"""🧾️ `decode-archive.py <picture> <storage.json> ...` lists every stored key, splits document archives into genesis pack, history
(spr) and members, and searches each part, and every other value whole, decompressed at every offset, for the markers and for 48
bytes from the middle of the picture."""
import base64, json, pathlib, sys

exec(pathlib.Path(__file__).with_name("decode-storage.py").read_text().split("arguments = sys.argv[1:]")[0])
whole = pathlib.Path(sys.argv[1]).read_bytes()
piece = whole[len(whole) // 2:][:48]
NEEDLES = {mark: list(spellings(mark).values()) for mark in ["Zebra secret 4711", "Typedsecret 88", "Kept line on page one"]} | {"PICTURE": [piece, piece.hex().encode(), piece.hex().upper().encode()]}


def varint(data, at):
    value = shift = 0
    while True:
        value |= (data[at] & 127) << shift
        shift += 7
        at += 1
        if data[at - 1] < 128:
            return value, at


def parts(data):
    at, found = 1, {}
    for name in ("genesis", "history"):
        length, at = varint(data, at)
        found[name], at = data[at:at + length], at + length
    members, at = varint(data, at)
    return found | ({"members": data[at:]} if members else {})


def hits(data):
    return sorted({mark for layer in layers(data, 3, set()) for mark, needles in NEEDLES.items() if any(needle in layer for needle in needles)})


for path in sys.argv[2:]:
    print(path.rsplit("/", 1)[-1])
    for row in json.load(open(path)):
        data, where = base64.b64decode(row["base64"]), row["where"]
        if where.endswith(".schema") or where.endswith(".mediaType"):
            continue
        short = where.replace("semio.backbone/documents/", "").replace("browser:data/os", "").replace("\\u0000", " ").replace('"', "")
        short = short if len(short) < 90 else short[:30] + "…" + short[-52:]
        if where.startswith("semio.backbone") and where.endswith(".archive") and data[:1] == b"\x01" and "/os\\u0000" not in where:
            print("  ", short, {name: (len(part), hits(part)) for name, part in parts(data).items()})
        else:
            print("  ", short, len(data), hits(data))
