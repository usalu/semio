"""🧮 Check numeric expression fixture with formulas."""
from pathlib import Path
import json
import sys
import sysconfig
cache = Path.home() / ".cache/uv/archive-v0"
extension = sysconfig.get_config_var("EXT_SUFFIX")
numpy = [str(p) for p in cache.glob("*") if (p / "numpy" / "_core" / ("_multiarray_umath" + extension)).is_file()]
sys.path[:0] = numpy[:1] + [str(p) for p in cache.glob("*") if any((p / module / "__init__.py").is_file() for module in ("formulas", "schedula", "regex"))]
import formulas
fixture = json.loads(Path(__file__).with_name("xlsx-numeric-evaluation-cases.json").read_text())
for case in fixture["cases"]:
    actual = float(formulas.Parser().ast(case["expression"])[1].compile()().tolist())
    assert actual == case["expected"], (case, actual)
print(f"formulas matched {len(fixture['cases'])} numeric expressions")
