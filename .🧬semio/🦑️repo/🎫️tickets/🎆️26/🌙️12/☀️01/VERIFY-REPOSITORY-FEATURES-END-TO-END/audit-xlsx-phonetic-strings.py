"""🔤 Verify base rich text and pronunciation annotations in XLSX witnesses."""

import json
from pathlib import Path
import subprocess
import sys
from xml.etree import ElementTree
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parent / "🗑️generated"
sys.path.insert(0, str(ROOT / "calamine"))
from python_calamine import CalamineWorkbook


WORKSHEET = "xl/worksheets/sheet1.xml"
SHARED_STRINGS = "xl/sharedStrings.xml"
CASES = (
    (WORKSHEET, b"<t>ID</t>", ("東", "京"), "とうきょう", 0),
    (SHARED_STRINGS, b"<t>  Pool  </t>", ("長", "崎"), "ながさき", 4),
)


def audit(profile):
    """📗 Independently compare visible Japanese rich text in one conformance class."""
    baseline = ROOT / f"schema-{profile}-pool.xlsx"
    output = ROOT / f"schema-{profile}-rich-phonetic.xlsx"
    with ZipFile(baseline) as source, ZipFile(output, "w") as saved:
        for info in source.infolist():
            contents = source.read(info)
            for path, marker, runs, reading, _ in CASES:
                if info.filename == path:
                    rich = "".join(f"<r><t>{run}</t></r>" for run in runs)
                    phonetic = f'<rPh sb="0" eb="2"><t>{reading}</t></rPh>'
                    assert contents.count(marker) == 1, (profile, path)
                    contents = contents.replace(marker, (rich + phonetic).encode())
            saved.writestr(info, contents)
    workbook = CalamineWorkbook.from_path(str(output))
    cells = workbook.get_sheet_by_index(0).to_python()[0]
    with ZipFile(output) as archive:
        for path, _, runs, reading, column in CASES:
            root = ElementTree.fromstring(archive.read(path))
            pronunciation = root.find(".//{*}rPh/{*}t").text
            assert pronunciation == reading, (profile, path, pronunciation)
            assert cells[column] == "".join(runs), (profile, path, cells[column])
            print(f"{profile} {path}: {cells[column]} with pronunciation annotation {pronunciation}")


def audit_empty_text(profile):
    """🧪 Exercise empty shared-string edits against the official schemas and Calamine."""
    baseline = ROOT / f"schema-{profile}-pool.xlsx"
    validator = Path(__file__).with_name("audit-xlsx-ecma-schema.py")
    marker = b"<t>  Pool  </t>"
    cases = (
        ("simple", b"<t/>", b"<t/><t>Edited</t>", b"<t>Edited</t>"),
        ("rich", b"<r><t/></r>", b"<r><t/></r><t>Edited</t>", b"<r><t>Edited</t></r>"),
    )
    for kind, original, invalid, edited in cases:
        for phase, contents, valid in (("original", original, True), ("invalid-edit", invalid, False), ("edited", edited, True)):
            output = ROOT / f"schema-{profile}-{kind}-empty-text-{phase}.xlsx"
            with ZipFile(baseline) as source, ZipFile(output, "w") as saved:
                for info in source.infolist():
                    payload = source.read(info)
                    if info.filename == SHARED_STRINGS:
                        assert payload.count(marker) == 1
                        payload = payload.replace(marker, contents)
                    saved.writestr(info, payload)
            result = subprocess.run(
                ["repo", "tools", "exec", "--light", "python", "--", "-B", str(validator), "--profile", profile, str(output)],
                capture_output=True, text=True, check=False,
            )
            assert (result.returncode == 0) == valid, (result.stdout, result.stderr)
            if valid:
                workbook = CalamineWorkbook.from_path(str(output))
                assert workbook.get_sheet_by_index(0).to_python()[0][4] == ("Edited" if phase == "edited" else "")
            else:
                assert SHARED_STRINGS in result.stdout, (result.stdout, result.stderr)
            print(f"{profile} {kind} {phase}: {'valid' if valid else 'schema violation'}")


def audit_registered_fixture(profile):
    """🔎 Cross-check the registered Rust law's exact neutral XML and values."""
    fixture_path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧪️tests/🧫️fixtures/phonetic-text/cases.json")
    fixture = json.loads(fixture_path.read_text())
    assert fixture["schema"] == "semio.xlsx.phonetic-text/v1" and profile in fixture["profiles"]
    replacements = {
        WORKSHEET: (b"<t>ID</t>", fixture["inline"]["xml"].encode()),
        SHARED_STRINGS: (b"<t>  Pool  </t>", fixture["shared"]["xml"].encode()),
    }
    output = ROOT / f"schema-{profile}-registered-phonetic.xlsx"
    with ZipFile(ROOT / f"schema-{profile}-pool.xlsx") as source, ZipFile(output, "w") as saved:
        for info in source.infolist():
            payload = source.read(info)
            if info.filename in replacements:
                before, after = replacements[info.filename]
                assert payload.count(before) == 1
                payload = payload.replace(before, after)
            saved.writestr(info, payload)
    validator = Path(__file__).with_name("audit-xlsx-ecma-schema.py")
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(validator), "--profile", profile, str(output)], check=True)
    cells = CalamineWorkbook.from_path(str(output)).get_sheet_by_index(0).to_python()[0]
    assert (cells[0], cells[4]) == (fixture["inline"]["value"], fixture["shared"]["value"])
    print(f"{profile} registered neutral fixture: {cells[0]}, {cells[4]}")


if __name__ == "__main__":
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B", str(Path(__file__).with_name("xlsx_schema_runtime.py")), "--setup"], check=True)
    for conformance in ("strict", "transitional"):
        audit(conformance)
        audit_empty_text(conformance)
        audit_registered_fixture(conformance)
