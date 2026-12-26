"""🔮️ Python hashlib and json as the independent oracle of the bulk record digest fixture: python3 gen-fixture.py <out.json>"""
import hashlib, json, sys

DOMAIN, PREFIX = "edit-forward", bytes(range(32))
ROWS = [("", "", 0, None), ("", "a", 1, None), ("", "", 0, 0), ("", "", 0, 3)]
for width in (64, 512, 4096):
    for lead in (width - 4, width - 3, width - 2, width - 1, width, width + 1):
        ROWS.append(("a" * lead, "é€🚀\"\\\n\t\r\b\f\u0001\u001f/", 2, None))
ROWS += [("", "semio é 🚀\n", 700, None), ("a", "\\\"", 2100, None), ("", "x", 9000, None), ("", "node-ä\t", 1, 300)]


def framed(part):
    return len(part).to_bytes(8, "big") + part


rows = []
for lead, unit, repeat, items in ROWS:
    text = lead[:1] * len(lead) + unit * repeat
    value = text if items is None else [text] * items
    canonical = json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()
    digest = hashlib.sha256(b"semio.artifact.cursor.v2" + framed(DOMAIN.encode()) + framed(PREFIX) + framed(canonical)).digest()
    rows.append({"lead": len(lead), "unit": unit, "repeat": repeat, "items": items, "canonicalBytes": len(canonical), "digest": list(digest)})
with open(sys.argv[1], "w", encoding="utf-8") as out:
    json.dump({"domain": DOMAIN, "prefix": list(PREFIX), "rows": rows}, out, ensure_ascii=False, indent=1)
    out.write("\n")
