"""🔎 Validates the simple-reference laws against openpyxl coordinates and tokenizer."""
from pathlib import Path
from openpyxl.formula.tokenizer import Tokenizer
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string

fixture = Path(__file__).parent / "🗑️generated" / "range-hit-candidate" / "span-law.txt"
for line in fixture.read_text().splitlines():
    formula, expected = line.split("|")
    if expected == "general":
        continue
    tokens = Tokenizer("=" + formula).items
    assert len(tokens) == 1 and tokens[0].type == "OPERAND" and tokens[0].subtype == "RANGE"
    ends = formula.replace("$", "").split(":")
    if len(ends) == 1:
        ends *= 2
    points = [coordinate_from_string(value) for value in ends]
    cols = [column_index_from_string(col) - 1 for col, _ in points]
    rows = [row for _, row in points]
    assert expected == ",".join(map(str, (min(rows), max(rows), min(cols), max(cols))))
print("openpyxl reference spans: 3")
