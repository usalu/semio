# 🛰️ Independent reader of the USDZ and COLMAP goldens: Python's zip reader, the USDZ alignment rule and the COLMAP
# line grammar.
import base64, io, json, pathlib, re, zipfile

fixtures = pathlib.Path(__file__).parent.parent / "🧫️fixtures"
fixture = json.loads((fixtures / "🔣️.json").read_text())


def golden(name):
    data = base64.b64decode((fixtures / f"📦️{name}.b64").read_text())
    archive = zipfile.ZipFile(io.BytesIO(data))
    assert archive.testzip() is None and all(entry.compress_type == zipfile.ZIP_STORED for entry in archive.infolist())
    return data, archive


data, archive = golden("usdz")
case = next(case for case in fixture["cases"] if case["name"] == "usdz")
assert archive.namelist() == case["expected"]["entries"]
for entry in archive.infolist():
    at = entry.header_offset
    start = at + 30 + int.from_bytes(data[at + 26:at + 28], "little") + int.from_bytes(data[at + 28:at + 30], "little")
    assert start % 64 == 0, entry.filename
usda = archive.read("model.usda").decode()
points = [tuple(map(float, triple.split(","))) for triple in re.findall(r"\(([^()]*)\)", re.search(r"points = \[(.*)\]\n", usda).group(1))]
assert [min(axis) for axis in zip(*points)] == case["expected"]["min"] and [max(axis) for axis in zip(*points)] == case["expected"]["max"]
assert [int(n) for n in re.search(r"faceVertexIndices = \[(.*)\]", usda).group(1).split(",")] == [i for t in fixture["mesh"]["indices"] for i in t]
assert archive.read("texture.png") == base64.b64decode(fixture["mesh"]["texture"]["base64"])

_, archive = golden("colmap")
assert archive.namelist() == ["cameras.txt", "images.txt", "points3D.txt"]
assert archive.read("cameras.txt").decode() == fixture["colmap"]["cameras"]
assert archive.read("images.txt").decode() == fixture["colmap"]["images"]
rows = [line.split() for line in archive.read("points3D.txt").decode().splitlines() if not line.startswith("#")]
assert [[float(v) for v in row[1:4]] for row in rows] == fixture["mesh"]["positions"]
assert [[int(v) for v in row[4:7]] for row in rows] == fixture["mesh"]["colors"]
print("ok")
