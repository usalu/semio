from decimal import Decimal
import json
from pathlib import Path
import struct
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


TENDER = Path("✏️s/🔌️plugins/📑️tender/🧪️tests")
WORK = Path(__file__).parent / "🗑️generated" / "swiss-wire"
REPRICE = json.loads((TENDER / "sia-reimport.json").read_text(encoding="utf-8"), parse_float=Decimal)
EDIT = json.loads((TENDER / "sia-preservation.json").read_text(encoding="utf-8"))
MEMBER = "SIAFILE.e1s"
COMPANION = "semio/tendering.json"
COMMENT_PREFIX = b"semio-tender/1\n"
ANNEX = "documents/devis.bin"
VARIANTS = ("comment", "sidecar")


def target(record, kind):
    return (
        record.startswith("G")
        and record[1:4] + record[7:13] == REPRICE["wirePosition"]
        and record[41] == kind
    )


def signed(value, precision, width):
    scaled = Decimal(value).scaleb(precision)
    assert scaled == scaled.to_integral_exact()
    return f"{int(scaled):+0{width}d}"


def fixture(variant):
    with ZipFile(WORK / f"{variant}-original.crbx") as source:
        records = source.read(MEMBER).decode("utf-8").splitlines()
        amounts = [i for i, record in enumerate(records) if target(record, "6")]
        assert len(amounts) == 1
        index = amounts[0]
        record = records[index]
        assert record[60] == "F"
        records[index] = (
            record[:44] + signed(REPRICE["quantity"], 3, 14) + record[58:60]
            + "A" + signed(REPRICE["price"], 2, 13) + record[74:]
        )
        records[1] += "   "
        with ZipFile(WORK / f"{variant}-foreign.crbx", "w", compression=ZIP_DEFLATED) as archive:
            archive.comment = source.comment if variant == "comment" else b"Issuer archive\xff"
            for name in source.namelist():
                data = ("\ufeff" + "\n".join(records) + "\n").encode("utf-8") if name == MEMBER else source.read(name)
                archive.writestr(name, data)
            annex = ZipInfo(ANNEX, (2024, 6, 7, 8, 10, 12))
            annex.compress_type = ZIP_DEFLATED
            annex.create_system = 3
            annex.external_attr = 0o100640 << 16
            annex.extra = struct.pack("<HH3s", 0x1234, 3, b"\x00\x10\xff")
            annex.comment = b"Planner annex\xff"
            archive.writestr(annex, bytes(range(256)) * 15)


def native(archive):
    if COMPANION in archive.namelist():
        return json.loads(archive.read(COMPANION), parse_float=Decimal)
    assert archive.comment.startswith(COMMENT_PREFIX)
    return json.loads(archive.comment[len(COMMENT_PREFIX):], parse_float=Decimal)


def local_annex(archive):
    info = archive.getinfo(ANNEX)
    archive.fp.seek(info.header_offset)
    header = archive.fp.read(30)
    assert header[:4] == b"PK\x03\x04"
    name_size, extra_size = struct.unpack_from("<HH", header, 26)
    return header + archive.fp.read(name_size + extra_size + info.compress_size)


def verify(variant):
    with (
        ZipFile(WORK / f"{variant}-foreign.crbx") as foreign,
        ZipFile(WORK / f"{variant}-edited.crbx") as edited,
    ):
        assert foreign.testzip() is None and edited.testzip() is None
        assert foreign.namelist() == edited.namelist()
        assert (COMPANION in edited.namelist()) == (variant == "sidecar")
        if variant == "sidecar":
            assert edited.comment == foreign.comment
        assert edited.read(ANNEX) == foreign.read(ANNEX)
        assert local_annex(edited) == local_annex(foreign)
        metadata = ("CRC", "compress_type", "compress_size", "date_time", "create_system", "external_attr", "extra", "comment")
        for field in metadata:
            assert getattr(edited.getinfo(ANNEX), field) == getattr(foreign.getinfo(ANNEX), field), field

        expected_native = native(foreign)
        expected_native["title"] = EDIT["projectTitle"]
        row = expected_native["items"][2]
        row.update(
            quantity=REPRICE["quantity"], price=REPRICE["price"], title=EDIT["positionTitle"],
            description="\n".join(EDIT["description"]), unit=EDIT["unit"],
        )
        assert native(edited) == expected_native

        before = foreign.read(MEMBER).decode("utf-8").split("\n")
        after = edited.read(MEMBER).decode("utf-8").split("\n")
        assert after[0].startswith("\ufeff") and after[-1] == "" and all("\r" not in line for line in after)
        assert after[0][:93] == before[0][:93] and after[0][123:] == before[0][123:]
        assert after[0][93:123].strip() == EDIT["projectTitle"]
        assert len(after) - len(before) == 1
        assert int(after[-2][45:58]) == int(before[-2][45:58]) + 1
        assert after[-2][:45] == before[-2][:45] and after[-2][58:92] == before[-2][58:92]
        assert after[-2][92:122].strip() == EDIT["projectTitle"] and after[-2][122:] == before[-2][122:]
        descriptions = [line for line in after if target(line, "3")]
        assert [line[92:].rstrip() for line in descriptions] == EDIT["description"]
        assert [line[13:17] for line in descriptions] == ["0101", "0201", "0301"]
        old_heading, = (line for line in before if target(line, "2"))
        heading, = (line for line in after if target(line, "2"))
        assert heading[:92] == old_heading[:92] and heading[92:].rstrip() == EDIT["positionTitle"]
        old_unit, = (line for line in before if target(line, "5"))
        unit, = (line for line in after if target(line, "5"))
        assert unit[:58] == old_unit[:58] and unit[60:] == old_unit[60:] and unit[58:60].strip() == EDIT["unit"]
        amount, = (line for line in after if target(line, "6"))
        assert amount[60] == "A"
        assert Decimal(amount[44:58]).scaleb(-3) == REPRICE["quantity"]
        assert Decimal(amount[61:74]).scaleb(-2) == REPRICE["price"]
        unchanged = [[line for line in records[1:-2] if not any(target(line, kind) for kind in "235")] for records in (before, after)]
        assert unchanged[0] == unchanged[1]
    print(f"{variant}: ZIP CRCs, companion, annex metadata, precise G6 amounts and all unrelated IfA18 records verified")


if __name__ == "__main__":
    operation = {"fixture": fixture, "verify": verify}[sys.argv[1]]
    for form in VARIANTS:
        operation(form)
