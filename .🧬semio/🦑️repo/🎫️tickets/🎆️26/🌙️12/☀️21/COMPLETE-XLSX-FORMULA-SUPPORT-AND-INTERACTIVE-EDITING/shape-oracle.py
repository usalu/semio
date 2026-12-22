"""Verify the worksheet array outputs against the third-party formulas implementation."""
import json
from pathlib import Path
import sys
import formulas

parser = formulas.Parser()
fixtures = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
for case in fixtures:
    raw = parser.ast("=" + case["oracleFormula"])[1].compile()()
    actual = [[int(v) if not isinstance(v, formulas.tokens.operand.XlError) else str(v) for v in row] for row in raw.tolist()]
    assert actual == case["result"], (case["formula"], actual, case["result"])
print(f"Verified {len(fixtures)} array expressions with formulas {formulas.__version__}")
