"""Compare language-neutral XLSX cases against the independent formulas package."""
import json
import math
from pathlib import Path
import sys
import formulas

parser = formulas.Parser()
cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
for case in cases:
    expression, expected = case["formula"], case["result"]
    result = parser.ast("=" + case.get("oracleFormula", expression))[1].compile()()
    actual = result.item() if hasattr(result, "item") else result
    matches = str(actual) == expected if isinstance(expected, str) else math.isclose(float(actual), expected, rel_tol=1e-12, abs_tol=1e-12)
    assert matches, (expression, actual, expected)
print(f"Verified {len(cases)} independent worksheet results with formulas {formulas.__version__}")
