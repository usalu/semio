"""🧮 Check neutral formula and cache selection with formulas."""
from pathlib import Path
import json
import sys
import sysconfig

cache = Path.home() / ".cache/uv/archive-v0"
extension = sysconfig.get_config_var("EXT_SUFFIX")
numpy = [str(p) for p in cache.glob("*") if (p / "numpy" / "_core" / ("_multiarray_umath" + extension)).is_file()]
sys.path[:0] = numpy[:1] + [str(p) for p in cache.glob("*") if any((p / module / "__init__.py").is_file() for module in ("formulas", "schedula", "regex"))]
import formulas
case = json.loads(Path(__file__).with_name("xlsx-cache-selection-cases.json").read_text())
value = float(formulas.Parser().ast(case["formula"])[1].compile()().tolist())
assert value == case["computed"]
actual = [not abs(cached - value) <= 1e-12 * max(abs(cached), abs(value), 1.0) for cached in case["cached"]]
assert actual == case["changed"], actual
print("formulas evaluator and neutral cache decisions matched")
