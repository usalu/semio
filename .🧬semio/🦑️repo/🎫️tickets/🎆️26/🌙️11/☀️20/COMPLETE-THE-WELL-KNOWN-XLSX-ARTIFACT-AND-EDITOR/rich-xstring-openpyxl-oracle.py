"""🧪 Cross-check the common XString subset with openpyxl's unescape."""
from pathlib import Path
import json
import sys
cache=Path.home()/".cache/uv/archive-v0"
for name in ("openpyxl","et_xmlfile"):
    package=next(cache.glob("*/"+name+"/__init__.py"))
    sys.path.insert(0,str(package.parent.parent))
import openpyxl
from openpyxl.utils.escape import unescape
fixture=json.loads(Path(__file__).with_name("rich-xstring-scalar-fixture.json").read_text())
assert "".join(unescape(group) for group in fixture["groups"])==fixture["expected"]
print("openpyxl",openpyxl.__version__,"common XString groups passed")
