import json
import re
import sqlite3
import sys

with sqlite3.connect(":memory:") as database:
    database.create_function(
        "positive_decimal",
        1,
        lambda text: int(text) if text is not None and re.fullmatch(r"\+?[0-9]{1,14}", text) and int(text) > 0 else None,
    )
    rows = json.load(sys.stdin)
    answers = [
        database.execute("select min(?, coalesce(positive_decimal(?), ?))", (row["admitted"], row["configured"], row["admitted"])).fetchone()[0]
        for row in rows
    ]
print(json.dumps(answers))
