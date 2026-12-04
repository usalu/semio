"""🧪 Compare portable schema validation with the recorded local xmllint baseline."""
import sys
from pathlib import Path
import subprocess

root = Path(__file__).parent
generated = root / "🗑️generated"
script = root / "audit-xlsx-ecma-schema.py"

def results(output):
    return [line for line in output.splitlines() if line.startswith(("  valid ", "  rejected ", "  no schema included "))]

for profile in ("strict", "transitional"):
    files = sorted(path for path in generated.glob(f"schema-{profile}-*.xlsx") if path.name not in (f"schema-{profile}-invalid.xlsx", f"schema-{profile}-core.xlsx", f"schema-{profile}-core-valid.xlsx", f"schema-{profile}-core-invalid-date.xlsx", f"schema-{profile}-malformed.xlsx"))
    files += [generated / f"array-create-{profile}.xlsx", generated / f"array-formula-{profile}.xlsx"]
    if profile == "transitional":
        files.append(generated / "dev-transitional-pool-saved.xlsx")
    for suffix, inputs, code in (("", files, 0), ("-invalid", [generated / f"schema-{profile}-invalid.xlsx"], 1)):
        baseline = (generated / f"xlsx-schema-xmllint-baseline-{profile}{suffix}.log").read_text()
        command = [sys.executable, str(script), "--profile", profile, *map(str, inputs)]
        run = subprocess.run(command, capture_output=True, text=True)
        (generated / f"xlsx-schema-lxml-{profile}{suffix}.log").write_text(run.stdout + run.stderr)
        assert run.returncode == code, (profile, suffix, run.returncode, run.stderr)
        assert results(run.stdout) == results(baseline), (profile, suffix, results(run.stdout), results(baseline))
        print(profile, suffix or "valid", len(inputs), "workbooks:", len(results(run.stdout)), "matching parts")

# Exercise the pinned Dublin Core/W3C chain and an invalid date with both engines.
import hashlib
import io
import json
from tempfile import TemporaryDirectory
from xml.etree import ElementTree
from zipfile import ZipFile

entries = json.loads((root / "xlsx-schema-inputs.json").read_text())
xsd = generated / "xsd"
with TemporaryDirectory(dir=generated) as temporary:
    directory = Path(temporary)
    opc = next(entry for entry in entries if entry.get("profile") == "opc")
    archive = (xsd / opc["path"]).read_bytes()
    assert hashlib.sha256(archive).hexdigest() == opc["sha256"]
    with ZipFile(io.BytesIO(archive)) as outer, ZipFile(io.BytesIO(outer.read(opc["member"]))) as inner:
        for name in inner.namelist():
            assert Path(name).name == name and name.endswith(".xsd")
            (directory / name).write_bytes(inner.read(name))
    catalog = ElementTree.Element("catalog", xmlns="urn:oasis:names:tc:entity:xmlns:xml:catalog")
    for entry in entries:
        if "system" not in entry:
            continue
        path = (xsd / entry["path"]).resolve()
        assert hashlib.sha256(path.read_bytes()).hexdigest() == entry["sha256"]
        ElementTree.SubElement(catalog, "system", systemId=entry["system"], uri=path.as_uri())
        ElementTree.SubElement(catalog, "uri", name=entry["system"], uri=path.as_uri())
    catalog_path = directory / "catalog.xml"
    ElementTree.ElementTree(catalog).write(catalog_path, encoding="utf-8", xml_declaration=True)
    import os
    env = dict(os.environ, XML_CATALOG_FILES=catalog_path.resolve().as_uri())
    original = generated / "schema-strict-core.xlsx"
    with ZipFile(original) as workbook:
        xml = workbook.read("docProps/core.xml")
    for label, content, expected in (("valid", xml, 0), ("invalid-date", xml.replace(b"2024-01-02T03:04:05Z", b"not-a-date"), 1)):
        oracle = subprocess.run(["xmllint", "--nonet", "--noout", "--schema", str(directory / "opc-coreProperties.xsd"), "-"], input=content, capture_output=True, env=env)
        assert (oracle.returncode == 0) == (expected == 0), oracle.stderr
        fixture = generated / f"schema-strict-core-{label}.xlsx"
        with ZipFile(original) as source, ZipFile(fixture, "w") as target:
            for info in source.infolist():
                target.writestr(info, content if info.filename == "docProps/core.xml" else source.read(info.filename))
        tested = subprocess.run([sys.executable, str(script), "--profile", "strict", str(fixture)], capture_output=True, text=True)
        assert tested.returncode == expected, (label, tested.stdout, tested.stderr)
        assert ("  valid docProps/core.xml" in tested.stdout) == (expected == 0), tested.stdout
        print("pinned metadata", label, "matches xmllint")

    malformed = generated / "schema-strict-malformed.xlsx"
    with ZipFile(original) as source, ZipFile(malformed, "w") as target:
        for info in source.infolist():
            target.writestr(info, b"<broken" if info.filename == "xl/worksheets/sheet1.xml" else source.read(info.filename))
    bad = subprocess.run([sys.executable, str(script), "--profile", "strict", str(malformed)], capture_output=True, text=True)
    assert bad.returncode == 1 and "rejected xl/worksheets/sheet1.xml (malformed XML)" in bad.stdout, (bad.stdout, bad.stderr)
    print("malformed worksheet rejected")

    import importlib.util
    spec = importlib.util.spec_from_file_location("portable_schema", script)
    portable = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(portable)
    resolver = portable.schema_resolver(directory)
    for forbidden in ("https://example.invalid/unpinned.xsd", (generated / "outside.xsd").resolve().as_uri()):
        try:
            resolver.resolve(forbidden, None, None)
        except OSError:
            pass
        else:
            raise AssertionError(f"resolver admitted unpinned import: {forbidden}")
    print("unpinned network and filesystem imports rejected")

    from zipfile import ZIP_DEFLATED
    def package(name, mutate):
        target = generated / f"package-identity-{name}.xlsx"
        with ZipFile(original) as source, ZipFile(target, "w", compression=ZIP_DEFLATED) as output:
            mutate(source, output)
        return target
    def verdict(name, mutate, success):
        path = package(name, mutate)
        turn = subprocess.run([sys.executable, str(script), "--profile", "strict", str(path)], capture_output=True, text=True)
        assert (turn.returncode == 0) == success, (name, turn.returncode, turn.stdout, turn.stderr)
        print("package identity", name, "accepted" if success else "rejected")
    verdict("empty", lambda source, output: None, False)
    def duplicate(source, output):
        for info in source.infolist(): output.writestr(info, source.read(info.filename))
        output.writestr("[Content_Types].xml", source.read("[Content_Types].xml"))
    verdict("duplicate", duplicate, False)
    def wrong_profile(source, output):
        for info in source.infolist():
            value = source.read(info.filename)
            if info.filename == "_rels/.rels": value = value.replace(b"http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument", b"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument")
            output.writestr(info, value)
    verdict("wrong-profile", wrong_profile, False)
    def bad_type(source, output):
        for info in source.infolist():
            value = source.read(info.filename)
            if info.filename == "[Content_Types].xml": value = value.replace(b"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml", b"application/xml")
            output.writestr(info, value)
    verdict("wrong-content-type", bad_type, False)
    def missing_workbook(source, output):
        for info in source.infolist():
            if info.filename != "xl/workbook.xml": output.writestr(info, source.read(info.filename))
    verdict("missing-workbook", missing_workbook, False)
    def moved(source, output):
        for info in source.infolist():
            name = info.filename
            value = source.read(name)
            if name in ("[Content_Types].xml", "_rels/.rels"): value = value.replace(b"xl/", b"other/")
            if name.startswith("xl/"): name = "other/" + name[3:]
            output.writestr(name, value)
    verdict("moved-workbook", moved, True)

    runtime = root / "xlsx_schema_runtime.py"
    fake = directory / "stale"
    (fake / "lxml").mkdir(parents=True)
    (fake / "lxml" / "__init__.py").write_text("__version__ = '0.0.0'\n")
    (fake / "lxml" / "etree.py").write_text("LXML_VERSION = (0, 0, 0)\n")
    code = "import sys; from pathlib import Path; sys.path.insert(0,sys.argv[1]); from xlsx_schema_runtime import load_lxml; load_lxml(Path(sys.argv[2]))"
    for name, target in (("missing", directory / "missing"), ("stale", fake)):
        checked = subprocess.run([sys.executable, "-B", "-c", code, str(root), str(target)], capture_output=True, text=True)
        assert checked.returncode != 0 and "RuntimeError" in checked.stderr, (name, checked.stderr)
        print("schema dependency", name, "rejected")
