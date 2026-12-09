"""🔎️ Validate downloaded House gbXML and SVG with the existing independent oracles."""
import importlib.util
import sys
from pathlib import Path
from lxml import etree

ROOT = Path.cwd() / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"

def load(name, relative):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

gbxml = load("bim_gbxml_oracle", "🧪️tests/🌿️export-bim-1-gbxml/🐍️.py")
svg = load("bim_svg_oracle", "🧪️tests/🎨️export-bim-1-svg/🐍️.py")
document = Path(sys.argv[1]).read_bytes()
schema = etree.XMLSchema(etree.parse(str(ROOT / "🧪️tests/🧫️fixtures/🌿️gbxml/📜️schema/GreenBuildingXML_Ver7.03.xsd")))
problems = gbxml.schema_problems(schema, document) + gbxml.audit(gbxml.Model(document))
if problems:
    raise AssertionError(problems)
table, _ = svg.measure(Path(sys.argv[2]).read_bytes())
if not table["views"]:
    raise AssertionError("House SVG contains no views")
print("gbXML schema and geometry audit passed; SVG views:", len(table["views"]))
