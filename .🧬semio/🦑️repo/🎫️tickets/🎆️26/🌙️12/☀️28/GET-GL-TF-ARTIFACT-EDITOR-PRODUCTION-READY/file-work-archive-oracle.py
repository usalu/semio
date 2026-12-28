import base64
import io
import json
from pathlib import Path
from zipfile import ZipFile, ZIP_STORED, ZIP_DEFLATED

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/👷️file-work/🧪️tests")
fixture = json.loads((root / "archive-work.json").read_text())
for case, method in zip(fixture["cases"], (ZIP_STORED, ZIP_DEFLATED), strict=True):
    payload = base64.b64decode(case["payload"].split(",", 1)[1], validate=True)
    assert len(payload) == case["rawBytes"]
    with ZipFile(io.BytesIO(payload)) as archive:
        entries = archive.infolist()
        assert len(entries) == case["members"]
        assert sum(entry.file_size for entry in entries) == case["expandedBytes"]
        assert entries[0].compress_type == method
        assert entries[0].filename == "model.gltf"
        assert json.loads(archive.read(entries[0])) == {"asset": {"version": "2.0"}}
print("stored and deflated fixture validated by Python zipfile")
