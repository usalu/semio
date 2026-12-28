from pathlib import Path
import io, json, zipfile
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🧵️intake/🧪️tests")
fixture = json.loads((root / "archives.json").read_text())
for case in fixture["cases"]:
    archive = zipfile.ZipFile(io.BytesIO(bytes(case["bytes"])))
    info = [entry for entry in archive.infolist() if not entry.is_dir()]
    if case["outcome"] == "done":
        def normalize(name):
            parts = []
            for part in name.replace("\\", "/").split("/"):
                if part in ("", "."): continue
                if part == "..": parts.pop()
                else: parts.append(part)
            return "/".join(parts)
        assert [normalize(entry.filename) for entry in info] == case["names"]
        assert [archive.read(entry).decode() for entry in info] == case["contents"]
    if case["outcome"] == "too-large": assert sum(entry.file_size for entry in info) > case["remaining"]
    if case["outcome"] == "duplicate": assert info[0].filename == "a/../x" and info[1].filename == "x"
    if case["outcome"] == "unsafe": assert info[0].filename.startswith("../")
print("Python zipfile verified", len(fixture["cases"]), "archive cases")
