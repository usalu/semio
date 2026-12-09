import sys, openpyxl
def dump(path):
    wb = openpyxl.load_workbook(path)
    out = {}
    for ws in wb.worksheets:
        out[ws.title] = {c.coordinate: c.value for row in ws.iter_rows() for c in row if c.value is not None}
    return out
saved, fixture = dump(sys.argv[1]), dump(sys.argv[2])
print("sheets:", list(saved), list(fixture))
print("cells saved/fixture:", {k: len(v) for k, v in saved.items()}, {k: len(v) for k, v in fixture.items()})
assert saved == fixture, "saved workbook differs from the imported fixture"
print("EQUAL")
