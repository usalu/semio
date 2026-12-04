"""🧪 Verify the ZIP64 directory geometry fixture with Python ZIP and binary parsing."""

from io import BytesIO
import json
from pathlib import Path
import struct
import zipfile


def directory_geometry(archive):
    eocd = archive.rindex(b"PK\x05\x06")
    locator = eocd - struct.calcsize("<IIQI")
    kind, disk, offset, disks = struct.unpack_from("<IIQI", archive, locator)
    if (kind, disk, disks) != (0x07064B50, 0, 1):
        return None
    wire = archive[offset:locator]
    layout = "<IQHHIIQQQQ"
    if len(wire) < struct.calcsize(layout):
        return None
    signature, size, _, _, disk, central_disk, local_count, count, extent, start = struct.unpack_from(layout, wire)
    if signature != 0x06064B50 or 12 + size > len(wire):
        return None
    if size < struct.calcsize(layout) - 12 or disk or central_disk or local_count != count:
        return None
    if start + extent > offset or count * struct.calcsize("<I6H3I5H2I") > extent:
        return None
    return {"count": count, "offset": start, "end": start + extent}


fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🧪️tests/🧫️fixtures/🧭️zip64-record/🔣️.json")
cases = json.loads(fixture.read_bytes())
for case in cases:
    archive = bytes(case["archive"])
    actual = directory_geometry(archive)
    assert actual == case["directory"], case["name"]
    if actual is not None:
        with zipfile.ZipFile(BytesIO(archive)) as reference:
            assert len(reference.infolist()) == actual["count"], case["name"]

print(f"Verified {len(cases)} ZIP64 directory fixtures")
