"""🧮️ Independent oracle of the plan: the parts and the number left out of every row of the fixture, counted from the numbers alone."""
import json, os, sys

table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))


def plan(row):
    """Declared tests all run; affected ones that are not declared already run up to the limit; both are cut into parts."""
    fresh = row["affected"] - row["shared"]
    total = row["declared"] + min(fresh, table["limit"])
    full, rest = divmod(total, table["size"])
    return [table["size"]] * full + ([rest] if rest else []), max(fresh - table["limit"], 0)


def hub(row):
    """Without a worker: every declared test, affected ones only until one part is full."""
    fresh = min(row["affected"] - row["shared"], table["limit"])
    return row["declared"] + max(0, min(fresh, table["size"] - row["declared"]))


wrong = [row["name"] for row in table["rows"] if plan(row) != (row["parts"], row["omitted"]) or hub(row) != row["hub"]]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["rows"]))
