import json
import math
import re
import sys
from decimal import ROUND_HALF_UP, Decimal
from pathlib import Path

from openpyxl import load_workbook

folder = Path(sys.argv[1]).resolve()
fixture = json.loads(Path("✏️s/🔌️plugins/📑️tender/🧪️tests/options.json").read_text(encoding="utf-8"))

TOKEN = re.compile(r'"[^"]*"|(?:(\w+)!)?\$?([A-Z])\$?(\d*)(?::\$?([A-Z])\$?(\d*))?(?![\w(])|[A-Z]+\(|<>|>=|<=|.')


def number(value):
    return value if isinstance(value, (int, float)) else 0


def matches(value, criterion):
    if criterion == ">0":
        return isinstance(value, (int, float)) and value > 0
    if criterion == "<>excluded":
        return value != "excluded"
    return value == criterion


def evaluate(book, sheet, address):
    value = book[sheet][address].value
    if not (isinstance(value, str) and value.startswith("=")):
        return value
    row = book[sheet][address].row

    def cell(name, column, index):
        found = evaluate(book, name, f"{column}{index}")
        return "" if found is None else found

    def area(name, column, first, last):
        return [cell(name, column, index) for index in range(int(first or 2), int(last or book[name].max_row) + 1)]

    functions = {
        "SUM": lambda values: sum(map(number, values)),
        "SUMIF": lambda tests, criterion, values: sum(number(v) for t, v in zip(tests, values) if matches(t, criterion)),
        "SUMIFS": lambda values, a, x, b, y: sum(number(v) for v, s, t in zip(values, a, b) if matches(s, x) and matches(t, y)),
        "ROUND": lambda v, places: float(Decimal(str(round(v, 10))).quantize(Decimal(1).scaleb(-places), ROUND_HALF_UP)),
        "IF": lambda test, a, b: a() if test else b(),
        "AND": lambda *tests: all(tests),
        "N": number,
        "MATCH": lambda wanted, values, _: values.index(wanted) + 1,
        "ROW": lambda: row,
    }
    code, depth = "", []
    for match in TOKEN.finditer(value[1:]):
        token = match.group(0)
        if match.group(2):
            name, column, first, last_column, last = match.group(1, 2, 3, 4, 5)
            name = name or sheet
            code += f"area({name!r},{column!r},{first!r},{last!r})" if last_column else f"cell({name!r},{column!r},{first})"
        elif token.endswith("(") and len(token) > 1:
            depth.append([token[:-1], 0])
            code += f"f[{token[:-1]!r}]("
        elif token == "(":
            depth.append(["", 0])
            code += token
        elif token == ")":
            name, commas = depth.pop()
            code += ")"
        elif token == ",":
            depth[-1][1] += 1
            code += "," + ("lambda:" if depth[-1][0] == "IF" else "")
        else:
            code += {"=": "==", "<>": "!="}.get(token, token)
    return eval(code, {"f": functions, "cell": cell, "area": area})


def expected(items, project_tax):
    buckets, uncounted = {}, Decimal(0)
    for item in items:
        if item["kind"] != "item":
            continue
        line = (Decimal(str(item["quantity"])) * Decimal(str(item["price"]))).quantize(Decimal("0.01"), ROUND_HALF_UP)
        if item.get("provisional") == "excluded" or item.get("variant"):
            uncounted += line
        else:
            rate = Decimal(str(item.get("tax", project_tax)))
            buckets[rate] = buckets.get(rate, Decimal(0)) + line
    net = sum(buckets.values())
    tax = sum((amount * rate / 100).quantize(Decimal("0.01"), ROUND_HALF_UP) for rate, amount in buckets.items())
    return float(net), float(tax), float(net + tax), float(uncounted)


def check(filename, items):
    path = folder / filename
    book = load_workbook(path)
    totals = expected(items, fixture["document"]["tax"])
    cached = load_workbook(path, data_only=True)["Project"]
    for address, wanted in zip(("B9", "B10", "B11", "B12"), totals):
        assert math.isclose(cached[address].value, wanted), (filename, address, "cached", cached[address].value, wanted)
        calculated = evaluate(book, "Project", address)
        assert math.isclose(calculated, wanted), (filename, address, "formula", calculated, wanted)
    return book


def marked(item):
    return item.get("provisional") == "excluded" or bool(item.get("variant"))


for filename, overrides in (("priced.xlsx", {}), ("mixed.xlsx", {"b": 7, "d": 7})):
    items = [{**item, **({"tax": overrides[item["id"]]} if item["id"] in overrides else {})} for item in fixture["document"]["items"]]
    book = check(filename, items)
    positions = book["Positions"]
    header = [cell.value for cell in positions[1]]
    for column in ("Provisional", "Alternative group", "Variant"):
        assert column in header, column
    for row, item in enumerate(items, 2):
        for column, key in (("Provisional", "provisional"), ("Alternative group", "group"), ("Variant", "variant")):
            assert positions.cell(row, header.index(column) + 1).value == item.get(key)
        if item["kind"] == "item":
            assert positions.cell(row, header.index("Amount") + 1).number_format.startswith("\\(") == marked(item), item["id"]

    edited = [dict(item) for item in items]
    for row, item in enumerate(edited, 2):
        if item["id"] in ("a", "c"):
            item["quantity"] += 3
            positions.cell(row, header.index("Quantity") + 1).value = item["quantity"]
    amount = header.index("Amount")
    totals = expected(edited, fixture["document"]["tax"])
    for address, wanted in zip(("B9", "B10", "B11", "B12"), totals):
        calculated = evaluate(book, "Project", address)
        assert math.isclose(calculated, wanted), (filename, address, "edited formula", calculated, wanted)

comparison = load_workbook(folder / "comparison.xlsx")["Positions"]
assert [comparison[f"{column}11"].value for column in "FH"] == [1050, 2100]
assert [comparison[f"{column}12"].value for column in "FH"] == [880, 1760]
assert comparison["F12"].number_format.startswith("\\(")
print("openpyxl: position type columns, parenthesis formats, cached totals and formula recalculation verified.")
