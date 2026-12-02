"""📗 Validate workbook XML parts against official ECMA-376 spreadsheet and OPC schemas."""

import argparse
import hashlib
import io
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from xml.etree import ElementTree
from zipfile import ZipFile


def metadata_catalog(directory, destination):
    """🗂️ Resolve the normative core-property schema imports from local, pinned originals."""
    catalog = ElementTree.Element("catalog", xmlns="urn:oasis:names:tc:entity:xmlns:xml:catalog")
    dublin = "http://dublincore.org/schemas/xmls/qdc/2003/04/02/"
    references = (
        (dublin + "dc.xsd", "dc.xsd", "bc1d454db1bb20dfb1867a3fe0cf007775fc4afa33a5df425c12d854f049f1f6"),
        (dublin + "dcterms.xsd", "dcterms.xsd", "6328c8b574c166f8ebc28d07231e6ee47121e9791689b70c3afa665f22099fed"),
        (dublin + "dcmitype.xsd", "dcmitype.xsd", "4980845d0bedcf45e707fa64eb47492ae4f95ac4ae42f5c3c68b58c0bc9e8e49"),
        ("http://www.w3.org/2001/03/xml.xsd", "xml-2001-03.xsd", "0ed94db44402526e7a683424d0bd4b65e5bc50e65d9b9a762b11b30bae06d0c8"),
    )
    for source, name, digest in references:
        path = directory / name
        assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, name
        uri = path.resolve().as_uri()
        ElementTree.SubElement(catalog, "system", systemId=source, uri=uri)
        ElementTree.SubElement(catalog, "uri", name=source, uri=uri)
    ElementTree.ElementTree(catalog).write(destination, encoding="utf-8", xml_declaration=True)
    return destination.resolve().as_uri()


ROOT = Path(__file__).parent / "🗑️generated" / "xsd"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--profile", choices=["strict", "transitional"], default="strict")
parser.add_argument("workbooks", nargs="+")
options = parser.parse_args()

strict = ("ECMA-376-1_5th_edition_december_2016.zip", "9d0bcad9cf06054785b03762fcfadbf6bab7e54a5f9d69434e34b7fd464d4129", "OfficeOpenXML-XMLSchema-Strict.zip")
transitional = ("part4.zip", "bd25da1109f73762356596918bf5ff8b74a1331642dba5f1c1d1dfc6bed34ecd", "OfficeOpenXML-XMLSchema-Transitional.zip")
ARCHIVES = (
    strict if options.profile == "strict" else transitional,
    ("ECMA-376-2_5th_edition_december_2021.zip", "1d489dc491168ea1f9e9a59063acc8dd5f02b4ad1d21aa7ec19ba9a58d020c70", "OpenPackagingConventions-XMLSchema.zip"),
)

def validate(directory):
    """🔬 Extract and validate in a private directory for this invocation."""
    for archive, digest, member in ARCHIVES:
        source = (ROOT / archive).read_bytes()
        assert hashlib.sha256(source).hexdigest() == digest, archive
        with ZipFile(io.BytesIO(source)) as outer, ZipFile(io.BytesIO(outer.read(member))) as inner:
            for name in inner.namelist():
                assert Path(name).name == name and name.endswith(".xsd")
                (directory / name).write_bytes(inner.read(name))

    schemas = {}
    for schema in sorted(directory.glob("*.xsd")):
        namespace = ElementTree.parse(schema).getroot().get("targetNamespace")
        assert namespace not in schemas, (namespace, schema, schemas.get(namespace))
        schemas[namespace] = schema

    failed = 0
    metadata_env = None
    for filename in options.workbooks:
        print(Path(filename).name, flush=True)
        with ZipFile(filename) as workbook:
            for name in sorted(workbook.namelist()):
                if not name.endswith((".xml", ".rels")):
                    continue
                data = workbook.read(name)
                namespace = ElementTree.fromstring(data).tag.removeprefix("{").split("}", 1)[0]
                schema = schemas.get(namespace)
                if schema is None:
                    print(f"  no schema included for {name} ({namespace})")
                    failed += 1
                    continue
                if schema.name == "opc-coreProperties.xsd" and metadata_env is None:
                    metadata_env = dict(os.environ, XML_CATALOG_FILES=metadata_catalog(ROOT / "metadata", directory / "catalog.xml"))
                environment = metadata_env if schema.name == "opc-coreProperties.xsd" else None
                result = subprocess.run(["xmllint", "--nonet", "--noout", "--schema", str(schema), "-"], input=data, capture_output=True, env=environment)
                if result.returncode == 0:
                    print(f"  valid {name} ({schema.name})")
                else:
                    print(f"  rejected {name} ({schema.name})")
                    print(result.stderr.decode("utf-8", errors="replace").strip())
                    failed += 1
    return failed > 0


with TemporaryDirectory(prefix="schema-", dir=ROOT.parent) as workspace:
    sys.exit(validate(Path(workspace)))
