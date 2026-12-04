"""📗 Validate workbook XML parts against official ECMA-376 spreadsheet and OPC schemas."""


import argparse
import hashlib
import io
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urlsplit
from urllib.request import url2pathname
from zipfile import BadZipFile, ZipFile

from xlsx_schema_runtime import load_lxml

etree = load_lxml()


class LocalSchemaResolver(etree.Resolver):
    """🔒 Resolve only extracted schemas and hash-checked metadata imports."""

    def __init__(self, directory, metadata):
        self.directory = directory.resolve()
        self.metadata = metadata

    def resolve(self, url, public_id, context):
        if url in self.metadata:
            return self.resolve_filename(str(self.metadata[url]), context)
        raw_path = Path(url)
        if raw_path.is_absolute():
            path = raw_path
        else:
            parsed = urlsplit(url)
            if parsed.scheme not in ("", "file") or parsed.netloc not in ("", "localhost"):
                raise OSError(f"schema import is not pinned: {url}")
            path = Path(url2pathname(parsed.path))
        if not path.is_absolute():
            path = self.directory / path
        path = path.resolve()
        if not path.is_relative_to(self.directory) and path not in self.metadata.values():
            raise OSError(f"schema import is outside the pinned schemas: {url}")
        return self.resolve_filename(str(path), context)


def schema_resolver(directory):
    """🗂️ Check and map the pinned normative metadata imports."""
    metadata = {}
    for entry in SCHEMAS:
        if "system" not in entry:
            continue
        path = (ROOT / entry["path"]).resolve()
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
            raise ValueError(f"metadata schema hash mismatch: {path}")
        metadata[entry["system"]] = path
    return LocalSchemaResolver(directory, metadata)


def xml_parser(resolver=None):
    """🛡️ Disable document entity expansion, DTD loading and network access."""
    parser = etree.XMLParser(resolve_entities=False, load_dtd=False, no_network=True)
    if resolver is not None:
        parser.resolvers.add(resolver)
    return parser


ROOT = Path(__file__).parent / "🗑️generated" / "xsd"
SCHEMAS = json.loads(Path(__file__).with_name("xlsx-schema-inputs.json").read_bytes())


def validate_package(workbook, profile):
    """🧭 Authenticate the OPC root relationship and its profile-specific workbook."""
    names = workbook.namelist()
    if len(names) != len(set(names)):
        raise ValueError("duplicate ZIP part name")
    for name in ("[Content_Types].xml", "_rels/.rels"):
        if name not in names:
            raise ValueError(f"missing required OPC part: {name}")
    content_ns = "http://schemas.openxmlformats.org/package/2006/content-types"
    rel_ns = "http://schemas.openxmlformats.org/package/2006/relationships"
    rel_types = {
        "strict": "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument",
        "transitional": "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument",
    }
    workbook_namespaces = {
        "strict": "http://purl.oclc.org/ooxml/spreadsheetml/main",
        "transitional": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    }
    types = etree.fromstring(workbook.read("[Content_Types].xml"), xml_parser())
    relationships = etree.fromstring(workbook.read("_rels/.rels"), xml_parser())
    if types.tag != f"{{{content_ns}}}Types" or relationships.tag != f"{{{rel_ns}}}Relationships":
        raise ValueError("invalid OPC root element")
    targets = [row for row in relationships if row.tag == f"{{{rel_ns}}}Relationship" and row.get("Type") in rel_types.values()]
    if len(targets) != 1 or targets[0].get("Type") != rel_types[profile] or targets[0].get("TargetMode", "Internal") != "Internal":
        raise ValueError("expected one internal officeDocument relationship for the selected profile")
    target = targets[0].get("Target", "")
    uri = urlsplit(target)
    if uri.scheme or uri.netloc or uri.query or uri.fragment or not uri.path or uri.path.startswith("//"):
        raise ValueError("invalid workbook target URI")
    part = uri.path.lstrip("/")
    decoded = unquote(part)
    if not part or "\\" in decoded or any(segment in ("", ".", "..") for segment in decoded.split("/")):
        raise ValueError("invalid workbook target path")
    if part not in names:
        raise ValueError(f"missing workbook part: {part}")
    defaults, overrides = {}, {}
    for row in types:
        if row.tag == f"{{{content_ns}}}Default":
            key = row.get("Extension", "").casefold()
            if not key or key in defaults:
                raise ValueError("duplicate or empty default content type")
            defaults[key] = row.get("ContentType")
        elif row.tag == f"{{{content_ns}}}Override":
            key = row.get("PartName", "")
            if not key or key in overrides:
                raise ValueError("duplicate or empty override content type")
            overrides[key] = row.get("ContentType")
    content_type = overrides.get("/" + part, defaults.get(part.rsplit(".", 1)[-1].casefold()))
    if content_type != "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml":
        raise ValueError("workbook content type is not an XLSX worksheet document")
    root = etree.fromstring(workbook.read(part), xml_parser())
    if root.tag != f"{{{workbook_namespaces[profile]}}}workbook":
        raise ValueError("workbook root does not match the selected profile")


def validate(directory, profile, workbooks):
    """🔬 Extract and validate in a private directory for this invocation."""
    for entry in (entry for entry in SCHEMAS if entry.get("profile") in (profile, "opc")):
        source = (ROOT / entry["path"]).read_bytes()
        if hashlib.sha256(source).hexdigest() != entry["sha256"]:
            raise ValueError(f"schema archive hash mismatch: {entry['path']}")
        with ZipFile(io.BytesIO(source)) as outer, ZipFile(io.BytesIO(outer.read(entry["member"]))) as inner:
            for name in inner.namelist():
                if Path(name).name != name or not name.endswith(".xsd"):
                    raise ValueError(f"invalid schema archive entry: {name}")
                (directory / name).write_bytes(inner.read(name))

    schemas = {}
    for schema in sorted(directory.glob("*.xsd")):
        namespace = etree.parse(str(schema), xml_parser()).getroot().get("targetNamespace")
        if namespace in schemas:
            raise ValueError(f"duplicate schema namespace {namespace}: {schema} and {schemas[namespace]}")
        schemas[namespace] = schema

    failed = 0
    resolver = schema_resolver(directory)
    compiled = {}
    for filename in workbooks:
        print(Path(filename).name, flush=True)
        workbook = None
        try:
            workbook = ZipFile(filename)
            validate_package(workbook, profile)
        except (BadZipFile, etree.XMLSyntaxError, ValueError) as error:
            if workbook is not None:
                workbook.close()
            print(f"  rejected package ({error})")
            failed += 1
            continue
        with workbook:
            for name in sorted(workbook.namelist()):
                if not name.endswith((".xml", ".rels")):
                    continue
                data = workbook.read(name)
                try:
                    document = etree.fromstring(data, xml_parser())
                except etree.XMLSyntaxError as error:
                    print(f"  rejected {name} (malformed XML)")
                    print(error)
                    failed += 1
                    continue
                namespace = etree.QName(document).namespace
                schema = schemas.get(namespace)
                if schema is None:
                    print(f"  no schema included for {name} ({namespace})")
                    failed += 1
                    continue
                if schema not in compiled:
                    compiled[schema] = etree.XMLSchema(etree.parse(str(schema), xml_parser(resolver)))
                validator = compiled[schema]
                if validator.validate(document):
                    print(f"  valid {name} ({schema.name})")
                else:
                    print(f"  rejected {name} ({schema.name})")
                    print(validator.error_log)
                    failed += 1
    return failed > 0


def main():
    """🚀 Validate selected workbooks with the pinned schema profile."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", choices=["strict", "transitional"], default="strict")
    parser.add_argument("workbooks", nargs="+")
    options = parser.parse_args()
    with TemporaryDirectory(prefix="schema-", dir=ROOT.parent) as workspace:
        return validate(Path(workspace), options.profile, options.workbooks)


if __name__ == "__main__":
    sys.exit(main())
