import io, json, re, sqlite3, sys, zipfile
from decimal import Decimal
from pathlib import Path
from xml.etree import ElementTree
from jsonschema import Draft202012Validator
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

root = Path(sys.argv[1])
vectors = json.loads((root / "validation-decimal-cases.json").read_text())
schema = json.loads((root / "validation-decimal-cases.schema.json").read_text())
Draft202012Validator(schema).validate(vectors)
db = sqlite3.connect(":memory:")
operators = {
    "between": "v BETWEEN lo AND hi", "notBetween": "v NOT BETWEEN lo AND hi",
    "equal": "v = lo", "notEqual": "v <> lo", "lessThan": "v < lo",
    "lessThanOrEqual": "v <= lo", "greaterThan": "v > lo", "greaterThanOrEqual": "v >= lo",
}

def bound(source):
    if not source or len(source.encode()) > 32 or not re.fullmatch(r"[+-]?(?:[0-9]+(?:[.][0-9]*)?|[.][0-9]+)", source):
        return None
    digits = re.sub(r"[^0-9]", "", source).lstrip("0")
    return float(Decimal(source)) if len(digits) <= 15 else None

def outcome(row):
    if row["target"] == "C1":
        return "not-applicable"
    op = row["operator"] or "between"
    paired = op in ("between", "notBetween")
    low = bound(row["formula1"])
    high = bound(row["formula2"])
    if low is None or (paired and (high is None or low > high)) or (not paired and row["formula2"] is not None):
        return "indeterminate"
    value = row["draft"]
    if isinstance(value, str):
        return "indeterminate"
    accepted = row["allowBlank"] if value is None else db.execute(
        f"SELECT {operators[op]} FROM (SELECT ? AS v, ? AS lo, ? AS hi)", (value, low, high)
    ).fetchone()[0]
    if accepted:
        return "accept"
    if not row["showAlert"]:
        return "no-alert"
    return "warning" if row["style"] == "warning" else "reject"

for row in vectors["cases"]:
    assert outcome(row) == row["expected"], row["id"]
    book = Workbook()
    rule = DataValidation(type="decimal", operator=row["operator"], formula1=row["formula1"],
                          formula2=row["formula2"], allowBlank=row["allowBlank"],
                          showErrorMessage=row["showAlert"], errorStyle=row["style"], sqref="A1:B2")
    book.active.add_data_validation(rule)
    book.active[row["target"]] = row["draft"]
    raw = io.BytesIO()
    book.save(raw)
    actual = load_workbook(raw).active.data_validations.dataValidation[0]
    assert (actual.type, actual.operator, actual.allowBlank, actual.showErrorMessage, actual.errorStyle, str(actual.sqref)) == (
        "decimal", row["operator"], row["allowBlank"], row["showAlert"], row["style"], "A1:B2"
    ), row["id"]
    xml = ElementTree.fromstring(zipfile.ZipFile(raw).read("xl/worksheets/sheet1.xml"))
    stored = xml.find(".//{*}dataValidation")
    for field in ("formula1", "formula2"):
        child = stored.find(f"{{*}}{field}")
        assert (child.text or "" if child is not None else None) == row[field], (row["id"], field)
print(f"{len(vectors['cases'])} decimal comparison and workbook custody cases passed")
