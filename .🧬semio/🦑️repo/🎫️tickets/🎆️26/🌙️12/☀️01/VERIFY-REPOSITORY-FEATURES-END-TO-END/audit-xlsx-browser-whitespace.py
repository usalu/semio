"""🧪 Check browser save evidence for significant XLSX inline whitespace in both profiles."""

from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile


TICKET = Path(__file__).resolve().parent
SHEET = "xl/worksheets/sheet1.xml"
XML_SPACE = "{http://www.w3.org/XML/1998/namespace}space"


def edited(source, output, target, control):
    """📝 Write the escaped-text edit and the selected whitespace error."""
    with zipfile.ZipFile(source) as incoming, zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED) as outgoing:
        root = ET.fromstring(incoming.read(SHEET))
        namespace = root.tag.split("}", 1)[0] + "}"
        cell = root.find(f".//{namespace}c[@r='{target}']")
        assert cell is not None
        if target == "E1":
            assert cell.get("t") == "s"
            cell.remove(cell.find(f"{namespace}v"))
            cell.set("t", "inlineStr")
            text = ET.SubElement(ET.SubElement(cell, f"{namespace}is"), f"{namespace}t")
        else:
            text = cell.find(f"{namespace}is/{namespace}t")
            assert text is not None
        text.text = "_x005F_x000D_" if control == "trimmed" else "  _x005F_x000D_  "
        if control == "xml-space":
            text.set(XML_SPACE, "preserve")
        else:
            text.attrib.pop(XML_SPACE, None)
        for entry in incoming.infolist():
            data = ET.tostring(root, encoding="utf-8") if entry.filename == SHEET else incoming.read(entry)
            outgoing.writestr(entry, data)


def main():
    """🔬 Exercise the production replay oracle with otherwise identical saved packages."""
    generated = TICKET / "🗑️generated"
    with tempfile.TemporaryDirectory(prefix="browser-space-", dir=generated) as directory:
        python = ["repo", "tools", "exec", "--light", "python", "--", "-B"]
        for profile in ("strict", "transitional"):
            for target, fixture, option in (("A1", "cdata-text", "--escaped-text"), ("E1", "pool", "--escaped-shared-text")):
                source = generated / f"schema-{profile}-{fixture}.xlsx"
                for control in ("exact", "trimmed", "xml-space"):
                    saved = Path(directory) / f"{profile}-{target}-{control}.xlsx"
                    edited(source, saved, target, control)
                    result = subprocess.run([*python, str(TICKET / "xlsx-strict-oracle.py"), "--profile", profile, option, str(source), str(saved)], capture_output=True, text=True)
                    schema = subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(TICKET / "audit-xlsx-ecma-schema.py"), "--profile", profile, str(saved)], capture_output=True, text=True)
                    assert (result.returncode == 0) == (control == "exact"), (profile, target, control, result.stdout, result.stderr)
                    assert (schema.returncode == 0) == (control != "xml-space"), (profile, target, control, schema.stdout, schema.stderr)
                    if control == "xml-space":
                        assert "xml:space is not allowed" in result.stderr, result.stderr
                    print(f"{profile} {target} {control}: PASS")


if __name__ == "__main__":
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(Path(__file__).with_name("xlsx_schema_runtime.py")), "--setup"], check=True)
    main()
