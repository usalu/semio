import io, json, zipfile
from pathlib import Path
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🧷️verified-member/🧪️tests/cases.json")
for case in json.loads(p.read_text())["cases"]:
    archive=zipfile.ZipFile(io.BytesIO(bytes(case["archive"])))
    try:
        body=archive.read("model.gltf").decode()
        assert case["outcome"]=="ready" and body==case["expected"]
    except zipfile.BadZipFile:
        assert case["outcome"]=="crc"
print("Python zipfile verified four canonical stored/deflated success and CRC cases")
