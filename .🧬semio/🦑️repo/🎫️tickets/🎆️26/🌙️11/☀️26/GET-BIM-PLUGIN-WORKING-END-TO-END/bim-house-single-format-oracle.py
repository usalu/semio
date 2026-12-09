"""🔎 Independently validate one isolated House download."""
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).parent
ROOT = Path.cwd() / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"

def load(name, file):
    spec = importlib.util.spec_from_file_location(name, file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

def inspect(kind, file):
    if kind == "gbxml":
        from lxml import etree
        oracle = load("gbxml", ROOT / "🧪️tests/🌿️export-bim-1-gbxml/🐍️.py")
        schema = etree.XMLSchema(etree.parse(str(ROOT / "🧪️tests/🧫️fixtures/🌿️gbxml/📜️schema/GreenBuildingXML_Ver7.03.xsd")))
        document = file.read_bytes()
        problems = oracle.schema_problems(schema, document) + oracle.audit(oracle.Model(document))
        if problems: raise AssertionError(problems)
    elif kind == "svg":
        oracle = load("svg", ROOT / "🧪️tests/🎨️export-bim-1-svg/🐍️.py")
        table, _ = oracle.measure(file.read_bytes())
        if not table["views"]: raise AssertionError("House SVG contains no views")
    elif kind in ("bcf", "pdf"):
        oracle = load("house", HERE / "bim-house-exports-oracle.py")
        if kind == "bcf" and "Check the headroom above the main stair" not in oracle.inspect_bcf(file): raise AssertionError("House stair issue missing")
        if kind == "pdf" and len(oracle.inspect_pdf(file)) != 3: raise AssertionError("House sheet set must contain three pages")
    else: raise ValueError("unsupported format")
    print(kind, "independent check passed")

if __name__ == "__main__":
    inspect(sys.argv[1], Path(sys.argv[2]))
