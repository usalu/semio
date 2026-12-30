"""🔎 Exercise and compare CRBX member data and metadata using Python's zipfile."""

import json
from io import BytesIO, UnsupportedOperation
from pathlib import Path
import struct
import sys
from zipfile import ZipFile


artifact = Path("✏️s/🔌️plugins/📑️tender/🗿️artifacts/sia")
case = json.loads((artifact / "🧪️tests/attachments.json").read_bytes())
directory = Path(sys.argv[1])

if sys.argv[2:] == ["--author"]:
    class StreamingOutput(BytesIO):
        def seek(self, offset, whence=0):
            raise UnsupportedOperation("streamed ZIP")

    streamed = StreamingOutput()
    with ZipFile(directory / "original.crbx") as original, ZipFile(streamed, "w") as external:
        external.comment = original.comment
        for info in original.infolist():
            contents = original.read(info)
            if info.filename in {item["name"] for item in case["attachments"]}:
                info.comment = "An original member comment".encode()
                info.extra = struct.pack("<HH3s", 0xC0DE, 3, b"abc")
            external.writestr(info, contents)
    (directory / "foreign.crbx").write_bytes(streamed.getvalue())
    sys.exit(0)


def local_record(path, info):
    with path.open("rb") as source:
        source.seek(info.header_offset)
        local = source.read(30)
        name, extra = struct.unpack_from("<HH", local, 26)
        descriptor = 16 if info.flag_bits & 8 else 0
        return local + source.read(name + extra + info.compress_size + descriptor)


for base in ("original", "foreign"):
    source = directory / f"{base}.crbx"
    revised = directory / ("edited.crbx" if base == "original" else "foreign-edited.crbx")
    with ZipFile(source) as old, ZipFile(revised) as new:
        assert old.testzip() is None and new.testzip() is None
        assert old.comment == new.comment == case["comment"].encode()
        assert old.namelist() == new.namelist()
        e1s = new.read(case["primary"])
        assert e1s[7:11] == b"CRBX" and e1s != old.read(case["primary"])
        companion = json.loads(new.read("semio/tendering.json"))
        row = next(row for row in companion["items"] if row["kind"] == "item")
        assert row["quantity"] == case["editedQuantity"]
        for item in case["attachments"]:
            name = item["name"]
            original, edited = old.getinfo(name), new.getinfo(name)
            assert old.read(name) == new.read(name) == bytes(item["bytes"])
            assert local_record(source, original) == local_record(revised, edited)
            for field in ("CRC", "external_attr", "internal_attr", "date_time", "compress_type", "comment", "extra"):
                assert getattr(original, field) == getattr(edited, field), (name, field)
print("Verified edited CRBX archives preserve auxiliary member data, comments and ZIP metadata.")
