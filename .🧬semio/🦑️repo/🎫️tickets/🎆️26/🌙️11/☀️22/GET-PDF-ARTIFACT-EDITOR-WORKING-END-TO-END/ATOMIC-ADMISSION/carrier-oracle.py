"""🧮️ Independent encoder of the atomic document carrier; prints the shared fixture."""
import hashlib, json

LAW = {"document": "document", "actor": "hub.v1.alice", "editId": "edit-image", "transaction": "tx-image",
       "tool": "s.test@1/*#editor#original-media", "schema": "s.test", "verb": "insert-image",
       "sourceRowBytes": 32768, "inverseBytes": 64, "partBytes": 65536, "maximumCarrierBytes": 2097152, "maximumRowPayloadBytes": 262144}


def number(value):
    out = bytearray()
    while True:
        byte, value = value & 127, value >> 7
        out.append(byte | (128 if value else 0))
        if not value:
            return bytes(out)


def blob(value):
    return number(len(value)) + value


def text(value):
    return blob(value.encode())


def payload(row, length):
    return bytes((row * 31 + index) % 251 for index in range(length)).hex().encode()


def rows_of(file_bytes, row_bytes):
    return [min(row_bytes, file_bytes - offset) for offset in range(0, file_bytes, row_bytes)]


def batch(lengths):
    out = bytearray(number(len(lengths)))
    for row, length in enumerate(lengths):
        out += text(f"{LAW['editId']}#{row}") + text(LAW["document"]) + text(LAW["actor"])
        out += number(1) + text("prior" if row == 0 else f"{LAW['editId']}#{row - 1}")
        out += number(0) + number(0)
        out += text(LAW["schema"]) + blob(payload(row, length)) + text(LAW["schema"]) + blob(b"0" * LAW["inverseBytes"])
        out += number(7) + number(9) + number(row) + number(3)
        out += text(LAW["transaction"]) + text(LAW["tool"]) + text(LAW["verb"])
    return bytes(out)


def carrier(name, file_bytes, row_bytes):
    lengths = rows_of(file_bytes, row_bytes)
    prepared = bytes([0x80, 0, 0x47, 0]) + text(LAW["editId"]) + batch(lengths)
    return {"name": name, "fileBytes": file_bytes, "rowBytes": row_bytes, "rows": len(lengths), "extent": len(prepared),
            "parts": -(-len(prepared) // LAW["partBytes"]), "sha256": hashlib.sha256(prepared).hexdigest()}


images = [carrier("100 KiB", 102400, 32768), carrier("300 KiB", 307200, 32768), carrier("512 KiB declared PNG maximum", 524288, 32768)]
refused = [{"name": "300 KiB in one row", "fileBytes": 307200, "rowBytes": 307200, "reason": "row-payload"}]
print(json.dumps({**LAW, "images": images, "refused": refused}, indent=2))
