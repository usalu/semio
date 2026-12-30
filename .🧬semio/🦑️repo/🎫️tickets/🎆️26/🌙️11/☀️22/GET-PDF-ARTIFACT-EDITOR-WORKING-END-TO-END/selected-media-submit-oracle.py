import json
import sqlite3
from pathlib import Path


class Frame:
    def __init__(self, value):
        self.data = bytes.fromhex(value)
        self.position = 0

    def take(self, size):
        if self.position + size > len(self.data):
            raise ValueError("truncated")
        value = self.data[self.position:self.position + size]
        self.position += size
        return value

    def byte(self):
        return self.take(1)[0]

    def unsigned(self):
        number = 0
        for shift in range(0, 70, 7):
            digit = self.byte()
            number |= (digit & 127) << shift
            if digit < 128:
                if number > 2**64 - 1 or (shift and digit == 0):
                    raise ValueError("invalid varint")
                return str(number)
        raise ValueError("invalid varint")

    def text(self, limit=None):
        size = int(self.unsigned())
        if limit is not None and (size == 0 or size > limit):
            raise ValueError("invalid text length")
        return self.take(size).decode("utf8")

    def option(self):
        tag = self.byte()
        if tag not in (0, 1):
            raise ValueError("invalid optional tag")
        return tag == 1

    def submit(self):
        if self.byte() != 37:
            raise ValueError("invalid command")
        result = dict(seq=self.unsigned(), port=self.text(), document=self.text(), revision=self.unsigned())
        result["checkpoint"] = self.text() if self.option() else None
        result["selector"] = None
        if self.option():
            if result["checkpoint"] is not None:
                raise ValueError("checkpoint and selector")
            result["selector"] = dict(kind="attachment", id=self.text(4096), canonicalRevision=list(self.take(32)))
        if self.position != len(self.data):
            raise ValueError("trailing bytes")
        return result


path = Path(__file__).parent / "🗑️generated/selected-media/wire.json"
trace = json.loads(path.read_text())
decoded = {}
for row in trace["valid"]:
    actual = Frame(row["hex"]).submit()
    assert actual == {k: v for k, v in row.items() if k not in ("name", "hex")}, row["name"]
    decoded[row["name"]] = actual
for row in trace["invalid"]:
    try:
        Frame(row["hex"]).submit()
    except ValueError:
        pass
    else:
        raise AssertionError(row["name"])

with sqlite3.connect(":memory:") as connection:
    connection.execute("CREATE TABLE sources (actor TEXT, document TEXT, port TEXT, prefix TEXT, canonical BLOB)")
    selected = decoded["attachment"]
    canonical = bytes(selected["selector"]["canonicalRevision"])
    connection.execute("INSERT INTO sources VALUES (?, ?, ?, ?, ?)", (
        "actor", selected["document"], selected["port"], str(int.from_bytes(canonical[:8], "big")), canonical
    ))
    for case in trace["authority"]:
        submitted = decoded["same-prefix-different-tail"] if case.get("useSamePrefixDifferentTail") else selected
        accepted = connection.execute(
            "SELECT EXISTS(SELECT 1 FROM sources WHERE actor=? AND document=? AND port=? AND prefix=? AND canonical=?)",
            (
                case.get("actor", "actor"), case.get("document", submitted["document"]),
                case.get("port", submitted["port"]), case.get("revision", submitted["revision"]),
                bytes(submitted["selector"]["canonicalRevision"])
            )
        ).fetchone()[0]
        assert bool(accepted) == case["accept"], case["name"]
print(f'{len(decoded)} accepted frames, {len(trace["invalid"])} rejected frames, {len(trace["authority"])} SQLite authority controls')
