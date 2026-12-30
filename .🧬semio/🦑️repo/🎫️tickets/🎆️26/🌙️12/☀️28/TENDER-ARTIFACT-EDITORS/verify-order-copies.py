"""📜 Verify X86 copies against the GAEB schema and the contents of the portable project."""
import json
from hashlib import sha256
from pathlib import Path
import subprocess
from urllib.request import urlopen
from zipfile import ZipFile

root = Path(__file__).parent / "🗑️generated"
source = root / "gaeb.zip"
if not source.exists():
    with urlopen("https://www.gaeb.de/wp-content/uploads/2026/12/2026-09_Leistungsverzeichnis.zip", timeout=40) as response:
        source.write_bytes(response.read())
schema = "GAEB_DA_XML_86_3.4_2026-09.xsd"
with ZipFile(source) as archive:
    for name in (schema, "GAEB_DA_XML_Lib_3.4_2026-09.xsd"):
        (root / name).write_bytes(archive.read(name))
for stem in ("direct", "rich", "supplement"):
    whole = root / ("offline-" + stem + ".x86")
    plain = root / (stem + "-plain.x86")
    with ZipFile(root / (stem + "-package.tender.zip")) as project:
        assert project.testzip() is None
        assert project.read("original.bin") == whole.read_bytes()
        manifest = json.loads(project.read("manifest.json"))
        assert manifest["original"].endswith(".x86")
        assert sha256(project.read("current.tendering")).hexdigest() == manifest["currentSha256"]
        binding = json.dumps(["original",manifest["original"],None,sha256(whole.read_bytes()).hexdigest()], separators=(",", ":"), ensure_ascii=False)
        assert sha256(binding.encode()).hexdigest() == manifest["originalSha256"]
        assert json.loads(project.read("current.tendering"))["items"]
    for path in (whole, plain):
        subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, path.name], cwd=root, check=True)
    assert b"semio-tender-v2:" not in plain.read_bytes()
    if stem == "supplement":
        assert b"<AcceptType>Abnahme vor Ort</AcceptType>" in plain.read_bytes()
