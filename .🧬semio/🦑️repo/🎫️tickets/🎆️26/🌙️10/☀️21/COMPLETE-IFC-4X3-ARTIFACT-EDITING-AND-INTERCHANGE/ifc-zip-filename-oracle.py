import hashlib
import io
import json
import os
from pathlib import Path
import struct
import zipfile

root = Path(__file__).resolve().parent
fixture = json.loads((root / "ifc-zip-filename-cases.json").read_text(encoding="utf-8"))
source_path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc")
source = source_path.read_bytes()
out = Path(os.environ.get("IFC_CAPTURE_DIR", str(root / "🗑️generated/ifc-zip-filename")))
out.mkdir(parents=True, exist_ok=True)
results = []
for case in fixture["cases"]:
    central_name = bytes.fromhex(case["centralHex"])
    local_name = bytes.fromhex(case.get("localHex", case["centralHex"]))
    if len(central_name) != len(local_name):
        raise ValueError("local and central names must have identical byte lengths")
    sink = io.BytesIO()
    with zipfile.ZipFile(sink, "w", compression=zipfile.ZIP_STORED) as archive:
        archive.writestr("A" * len(central_name), source)
    data = bytearray(sink.getvalue())
    central_offset = struct.unpack_from("<I", data, len(data) - 6)[0]
    assert data[:4] == b"PK\x03\x04" and data[central_offset:central_offset + 4] == b"PK\x01\x02"
    data[30:30 + len(local_name)] = local_name
    data[central_offset + 46:central_offset + 46 + len(central_name)] = central_name
    if case["utf8"]:
        struct.pack_into("<H", data, 6, 0x800)
        struct.pack_into("<H", data, central_offset + 8, 0x800)
    path = out / (case["id"] + ".ifczip")
    path.write_bytes(data)
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            entries = archive.infolist()
            assert len(entries) == 1
            name = entries[0].filename
            payload = archive.read(entries[0])
            assert payload == source
            if case["accepted"]:
                assert name == case["name"]
            oracle = {"name": name, "payloadSha256": hashlib.sha256(payload).hexdigest()}
    except (UnicodeDecodeError, zipfile.BadZipFile) as failure:
        if case["accepted"]:
            raise
        oracle = {"error": type(failure).__name__}
    results.append({"id": case["id"], "archive": path.name, "oracle": oracle})
(out / "oracle.json").write_text(json.dumps({"sourceSha256": hashlib.sha256(source).hexdigest(), "cases": results}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print("IFC ZIP filename fixtures:", out, "source SHA256:", hashlib.sha256(source).hexdigest())
