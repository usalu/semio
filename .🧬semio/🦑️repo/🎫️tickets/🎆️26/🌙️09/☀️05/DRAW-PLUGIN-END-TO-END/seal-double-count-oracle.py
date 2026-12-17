import json
import sqlite3
from pathlib import Path

case = json.loads(Path(__file__).with_name("seal-double-count-cases.json").read_text())
actual = sqlite3.connect(":memory:").execute(
    "SELECT (? - ?) + ?, (? - ?) + ? + ?, (? - ?) >= ?",
    (case["ceiling"], case["fixed"], case["fixed"], case["ceiling"], case["fixed"], case["fixed"], case["allocated"], case["ceiling"], case["fixed"], case["allocated"]),
).fetchone()
assert actual == (case["expectedQuote"], case["oldQuote"], 1), actual
print("SQLite confirmed exact funded boundary and duplicate-page overquote")
