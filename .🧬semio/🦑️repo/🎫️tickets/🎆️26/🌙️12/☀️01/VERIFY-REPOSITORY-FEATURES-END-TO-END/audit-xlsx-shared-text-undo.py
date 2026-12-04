"""🧪 Exercise shared-string Undo validation on independently repacked workbooks."""

from pathlib import Path
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
import zipfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
profiles = {
    "strict": "http://purl.oclc.org/ooxml/spreadsheetml/main",
    "transitional": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
}

for profile, namespace in profiles.items():
    source = generated / f"schema-{profile}-pool.xlsx"
    with zipfile.ZipFile(source) as workbook:
        parts = {name: workbook.read(name) for name in workbook.namelist()}
    worksheet = "xl/worksheets/sheet1.xml"
    strings = "xl/sharedStrings.xml"
    original = ET.fromstring(parts[worksheet])
    cell = original.find(f".//{{{namespace}}}c[@r='E1']")
    assert cell is not None and cell.get("t") == "s"
    shared_index = int(cell.findtext(f"{{{namespace}}}v"))
    pool = ET.fromstring(parts[strings])
    value = "".join(list(pool)[shared_index].itertext())
    cell.clear()
    cell.attrib.update(r="E1", t="inlineStr")
    ET.SubElement(ET.SubElement(cell, f"{{{namespace}}}is"), f"{{{namespace}}}t").text = value
    styled = ET.fromstring(parts[worksheet])
    unrelated = next(candidate for candidate in styled.iter(f"{{{namespace}}}c") if candidate.get("r") != "E1")
    unrelated.set("s", "1")
    cases = (
        ("restored", {}, None),
        ("inline", {worksheet: ET.tostring(original)}, "undo changed the physical shared-string cell"),
        ("changed-table", {strings: parts[strings] + b"\n"}, "undo changed the shared-string table"),
        ("unrelated-style", {worksheet: ET.tostring(styled)}, "undo changed an unrelated physical worksheet cell"),
    )
    with tempfile.TemporaryDirectory(prefix=f"shared-undo-{profile}-", dir=generated) as output:
        for name, changes, refusal in cases:
            candidate = Path(output) / f"{name}.xlsx"
            with zipfile.ZipFile(candidate, "w", compression=zipfile.ZIP_DEFLATED) as workbook:
                for part, data in parts.items():
                    workbook.writestr(part, changes.get(part, data))
            command = [sys.executable, "-B", str(ticket / "xlsx-strict-oracle.py"), "--profile", profile, "--restored-shared-text", str(source), str(candidate)]
            result = subprocess.run(command, capture_output=True, text=True)
            if refusal is None:
                assert result.returncode == 0 and "undo restored the exact shared-string cell" in result.stdout, result.stderr
            else:
                assert result.returncode != 0 and refusal in result.stderr, result.stderr
            print(profile, name, "PASS")
