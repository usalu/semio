"""🧮 Check array fixture results with the independent formulas evaluator."""

import json
import pathlib
import sys
import sysconfig

cache = pathlib.Path.home() / ".cache/uv/archive-v0"
extension = sysconfig.get_config_var("EXT_SUFFIX")
numpy = [str(p) for p in cache.glob("*") if (p / "numpy" / "_core" / ("_multiarray_umath" + extension)).is_file()]
sys.path[:0] = numpy[:1] + [str(p) for p in cache.glob("*") if any((p / module / "__init__.py").is_file() for module in ("formulas", "schedula", "regex"))]
import formulas

fixture = json.loads(pathlib.Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️array-evaluation/🔣️.json").read_text())
values = [[fixture["values"][key]] for key in ("A2", "A3", "A4")]
for case in fixture["cases"]:
    function = formulas.Parser().ast("=" + case["formula"])[1].compile()
    result = function(values).tolist()
    flat = [str(value) if type(value).__name__ == "XlError" else value for row in result for value in row]
    assert flat == case["expected"], (case["id"], flat)
    print(case["id"], flat)
for case in fixture["matrixCases"]:
    function = formulas.Parser().ast("=" + case["formula"])[1].compile()
    result = function(case["input"]).tolist()
    flat = [value for row in result for value in row]
    assert flat == case["expected"], (case["id"], flat)
    print(case["id"], flat)
print("formulas", formulas.__version__)
