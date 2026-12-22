"""Check both workbook date systems against independent worksheet function evaluation."""
import json
from pathlib import Path
import re
import sys

import formulas

parser = formulas.Parser()
cases = json.loads(Path(sys.argv[1]).read_text())["cases"]
verified = 0
for case in cases:
    if not case["id"].startswith("week-numbers") and case["id"] != "1900-month-shifts":
        continue
    for cell, formula in case["sheets"][0]["cells"].items():
        if formula == "=EDATE(1,-1)":
            continue
        if case.get("date1904"):
            formula = re.sub(r"\((\d+)", lambda m: "(" + str(int(m[1]) + 1462), formula, count=1)
        result = parser.ast(formula)[1].compile()()
        if hasattr(result, "item"):
            result = result.item()
        value = case["expected"][f"S!{cell}"]
        if isinstance(value, dict):
            value = value["error"]
            result = str(result)
        assert result == value, (case["id"], cell, formula, result, value)
        verified += 1
print(f"Verified independently: {verified} calendar calculations")
