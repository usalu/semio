from pathlib import Path
import json
import re
import sys
from jsonschema import Draft202012Validator
from openpyxl.utils.cell import coordinate_to_tuple

fixtures = Path(sys.argv[1])
load = lambda file: json.loads((fixtures / file).read_text(encoding="utf-8"))
cases = load("goto-target.json")
Draft202012Validator(load("goto-target.schema.json")).validate(cases)
for case in cases:
    name = case["input"].strip()
    rule = {"kind": "invalid"}
    if re.fullmatch(r"\$?[A-Za-z]{1,3}\$?[0-9]+", name):
        row, column = coordinate_to_tuple(name.replace("$", "").upper())
        if 1 <= row <= 1048576 and 1 <= column <= 16384:
            rule = {"kind": "cell", "row": row, "column": column - 1}
    if rule["kind"] == "invalid" and 1 <= len(name) <= 255:
        if (re.fullmatch(r"[A-Za-z_\\][A-Za-z0-9_.]*", name) and name.upper() not in ("R","C")
            and not re.fullmatch(r"R[0-9]+C[0-9]+", name.upper())):
            rule = {"kind": "name", "name": name}
    assert rule == case["expected"], (case["input"], rule, case["expected"])
print(f"{len(cases)} navigation target cases matched independent openpyxl and JSON Schema")
