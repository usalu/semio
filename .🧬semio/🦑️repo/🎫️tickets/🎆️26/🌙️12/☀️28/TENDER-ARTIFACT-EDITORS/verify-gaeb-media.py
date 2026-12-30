import base64
import json
from pathlib import Path
import struct
import subprocess
import xml.etree.ElementTree as ET
import zlib

ticket = Path(__file__).parent
generated = ticket / "🗑️generated/gaeb-media"
fixtures = Path("✏️s/🔌️plugins/📑️tender/formats/tests")
expected = json.loads((fixtures / "gaeb-media.json").read_text())
png = base64.b64decode(expected["base64"], validate=True)
assert png.startswith(b"\x89PNG\r\n\x1a\n")
cursor = 8
while cursor < len(png):
    length, kind = struct.unpack_from(">I4s", png, cursor)
    data = png[cursor + 8:cursor + 8 + length]
    crc = struct.unpack_from(">I", png, cursor + 8 + length)[0]
    assert zlib.crc32(kind + data) == crc
    if kind == b"IHDR":
        assert list(struct.unpack_from(">II", data)) == expected["dimensions"]
    cursor += length + 12
assert cursor == len(png)

lv = fixtures / "gaeb-media.x83"
quantity = fixtures / "gaeb-media.x31"
for phase, source, versions in [
    (83, lv, [("34", "3.4", "2026-09"), ("33", "3.3", "2021-05")]),
    (31, quantity, [("31", "3.4", "2026-09"), ("31-33", "3.3", "2023-01")]),
]:
    for directory, version, edition in versions:
        file = source
        if version != "3.4":
            file = generated / f"gaeb-media-{directory}.x{phase}"
            file.write_text(source.read_text().replace("/3.4", "/" + version)
                .replace(">3.4<", ">" + version + "<").replace(">2026-09<", ">" + edition + "<"))
        schema = generated / directory / f"GAEB_DA_XML_{phase}_{version}_{edition}.xsd"
        subprocess.run(["xmllint", "--nonet", "--noout", "--schema", schema, file], check=True)

for source in (lv, quantity):
    root = ET.parse(source).getroot()
    for element in root.iter():
        kind = element.tag.rsplit("}", 1)[-1]
        if kind in {"Image", "image"}:
            assert base64.b64decode("".join(element.text.split()), validate=True) == png
        if kind == "Attachment":
            fields = {child.tag.rsplit("}", 1)[-1]: child.text for child in element}
            data = base64.b64decode(fields["Data"], validate=True)
            if fields["Type"] == "png":
                assert data == png
            else:
                file = generated / "plan.pdf"
                file.write_bytes(data)
                info = subprocess.check_output(["pdfinfo", file], text=True)
                assert any(line.startswith("Pages:") and line.split()[-1] == "1" for line in info.splitlines())
print("XML schema, PNG CRC and PDF payload verification passed.")
