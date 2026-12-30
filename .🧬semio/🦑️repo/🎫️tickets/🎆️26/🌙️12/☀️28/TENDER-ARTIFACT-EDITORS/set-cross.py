from decimal import Decimal, ROUND_HALF_UP
from io import BytesIO
import json
from pathlib import Path
import sys
from zipfile import ZipFile, ZIP_DEFLATED


root = Path(__file__).parent / "🗑️generated" / "set-cross"
manifest_name = "semio-sia-set.json"
primary = "SIAFILE.e1s"
attachment = "semio/tendering.json"
prefix = b"semio-tender/1\n"
regular = "vat-8.10.crbx"
reduced = "vat-2.60.crbx"
exempt = "vat-0.00.crbx"
parts = [
    {"name": exempt, "rate": Decimal("0")},
    {"name": reduced, "rate": Decimal("2.6")},
    {"name": regular, "rate": Decimal("8.1")},
]


def decode(value):
    return json.loads(value, parse_float=Decimal)


def contents(archive):
    assert archive.testzip() is None
    names = archive.namelist()
    assert len(set(names)) == len(names)
    return {name: archive.read(name) for name in names}


def open_set(name, expected_name, manifest_document):
    expected = decode((root / (expected_name + ".json")).read_bytes())
    with ZipFile(root / (name + ".sia.zip")) as archive:
        members = contents(archive)
    assert set(members) == {manifest_name, *(part["name"] for part in parts)}
    manifest = decode(members[manifest_name])
    assert manifest["version"] == 1
    assert manifest["parts"] == parts
    assert manifest["document"] == decode((root / (manifest_document + ".json")).read_bytes())
    for part in parts:
        name, rate = part["name"], part["rate"]
        rows = [row for row in expected["items"] if row["kind"] == "item" and row.get("tax", expected["tax"]) == rate]
        with ZipFile(BytesIO(members[name])) as member:
            inner = contents(member)
            if expected_name == "long":
                assert set(inner) == {primary, attachment}
                assert not member.comment
                companion = decode(inner[attachment])
            else:
                assert set(inner) == {primary}
                assert member.comment.startswith(prefix)
                companion = decode(member.comment[len(prefix):])
        assert companion["tax"] == rate
        assert "tax" not in companion["items"][0]
        assert [row["id"] for row in companion["items"] if row["kind"] == "item"] == [row["id"] for row in rows]
        records = inner[primary].decode().splitlines()
        assert records[0][7:11] == "CRBX"
        assert [Decimal(record[74:81]) / 100 for record in records if record.startswith("C001203")] == ([rate] if rate else [])
        positions = [record for record in records if record.startswith("G") and record[41] == "6"]
        assert len(positions) == len(rows)
        net = 0
        expected_net = 0
        for record, row in zip(positions, rows):
            assert ".".join([record[1:4], record[7:10], record[10:13]]) == row["code"]
            quantity = Decimal(record[44:58]) / 1000
            price = Decimal(record[61:74].strip() or "0") / 100
            assert (quantity, price) == (row["quantity"], row["price"])
            net += cents(quantity * price)
            expected_net += cents(Decimal(row["quantity"]) * Decimal(row["price"]))
        assert net == expected_net
    return members


def cents(amount):
    return int((amount * 100).quantize(Decimal(1), rounding=ROUND_HALF_UP))


def rewrite_wire(blob, transform):
    output = BytesIO()
    with ZipFile(BytesIO(blob)) as source, ZipFile(output, "w", ZIP_DEFLATED) as result:
        result.comment = source.comment
        for name, value in contents(source).items():
            result.writestr(name, transform(value) if name == primary else value)
    return output.getvalue()


def edit_price(wire):
    records = wire.decode().split("\r\n")
    matches = [index for index, record in enumerate(records)
               if record.startswith("G211   111002") and record[41] == "6"]
    assert len(matches) == 1
    index = matches[0]
    original = records[index]
    assert original[60:74] == "F+000000007311"
    records[index] = original[:60] + "A+000000012345" + original[74:]
    return "\r\n".join(records).encode()


def edit_position_text(wire):
    assert b"Aushub" in wire
    return wire.replace(b"Aushub", b"Kies  ", 1)


def repackage(runtime, suffix, source, transform):
    path = root / (runtime + suffix + ".sia.zip")
    with ZipFile(path, "w", ZIP_DEFLATED) as result:
        for name, data in source.items():
            result.writestr(name, rewrite_wire(data, transform) if name == regular else data)


def wire(blob):
    with ZipFile(BytesIO(blob)) as member:
        return member.read(primary)


def record(blob, position):
    return next(line for line in wire(blob).splitlines()
                if line.startswith(position) and line[41] == ord("6"))


for runtime in sys.argv[2:] or ("browser", "native"):
    base = open_set(runtime, "document", "document")
    open_set(runtime + "-long", "long", "long")
    if sys.argv[1] == "prepare":
        repackage(runtime, "-external", base, edit_price)
        repackage(runtime, "-bad", base, edit_position_text)
    elif sys.argv[1] == "verify":
        external = open_set(runtime + "-external", "external", "document")
        revised = open_set(runtime + "-revised", "revised", "revised")
        before = record(external[regular], b"G211   111002")
        after = record(revised[regular], b"G211   111002")
        assert before[60:74] == b"A+000000012345"
        assert after == before[:61] + b"+000000023456" + before[74:]
        assert wire(revised[regular]) == wire(external[regular]).replace(before, after, 1)
        assert revised[exempt] == external[exempt] == base[exempt]
        print(f"Python validated {runtime} store/deflate CRCs, wire amounts, both companion layouts and revision fidelity")
    else:
        raise ValueError("Provide prepare or verify")
