"""🧪 Independently validate OCR custody claims against an actor-captured source."""
import json
import math
import re
from copy import deepcopy
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("ocr-custody-vectors.json").read_text())
base = fixture["base"]
MAX_U64 = (1 << 64) - 1
def valid_u64(value, nonzero=False):
    return isinstance(value, str) and re.fullmatch(r"0|[1-9][0-9]{0,19}", value) is not None and (1 if nonzero else 0) <= int(value) <= MAX_U64
def rect(value):
    return isinstance(value, list) and len(value) == 4 and all(isinstance(n, (int, float)) and not isinstance(n, bool) and math.isfinite(n) for n in value) and value[0] < value[2] and value[1] < value[3]
def valid(claim, source):
    try:
        g = claim["geometry"]
        matrix = g["pixelToPage"]
        if not (valid_u64(claim["operation"], True) and valid_u64(claim["generation"])):
            return False
        if not (rect(g["mediaBox"]) and rect(g["cropBox"])):
            return False
        if not (isinstance(g["userUnit"], (float, int)) and not isinstance(g["userUnit"], bool) and math.isfinite(g["userUnit"]) and g["userUnit"] > 0):
            return False
        if g["rotation"] not in (0, 90, 180, 270):
            return False
        if not all(isinstance(n, int) and not isinstance(n, bool) and n > 0 for n in (g["rasterWidth"], g["rasterHeight"])):
            return False
        if g["rasterWidth"] * g["rasterHeight"] > 40_000_000:
            return False
        if not (len(matrix) == 6 and all(isinstance(n, (int, float)) and not isinstance(n, bool) and math.isfinite(n) for n in matrix)):
            return False
        determinant = matrix[0] * matrix[3] - matrix[1] * matrix[2]
        if not math.isfinite(determinant) or determinant == 0:
            return False
        if len(claim["revision"]) != 32 or any(type(n) is not int or n < 0 or n > 255 for n in claim["revision"]):
            return False
        return claim == source
    except (KeyError, TypeError, OverflowError):
        return False

for row in fixture["cases"]:
    claim = deepcopy(base)
    claim.update(row.get("patch", {}))
    claim["geometry"].update(row.get("geometryPatch", {}))
    assert valid(claim, base) == row["accept"], row["name"]
assert base["operation"] != base["generation"]
assert int(base["operation"]) > (1 << 62)
print(f'{len(fixture["cases"])} independent custody vectors passed')
