from datetime import datetime, timedelta
from io import BytesIO
from openpyxl import Workbook, load_workbook
from pathlib import Path
import json
from openpyxl.utils.datetime import WINDOWS_EPOCH, MAC_EPOCH, from_excel, to_excel

cases = json.loads((Path(__file__).parent / "cross-epoch-cases.json").read_text())["cases"]
epochs = {1900: WINDOWS_EPOCH, 1904: MAC_EPOCH}
for case in cases:
    kind = case["kind"]
    if kind == "date":
        value = from_excel(case["source"], epochs[case["sourceEpoch"]])
        assert value.isoformat() == case["expected"], case["id"]
        assert to_excel(value, epochs[case["targetEpoch"]]) == case["target"], case["id"]
    elif kind == "time":
        assert from_excel(case["source"], epochs[case["sourceEpoch"]]).isoformat() == case["expected"]
        assert from_excel(case["target"], epochs[case["targetEpoch"]]).isoformat() == case["expected"]
    elif kind == "duration":
        assert str(from_excel(case["source"], epochs[case["sourceEpoch"]], timedelta=True)) == case["expected"]
        assert from_excel(case["source"], epochs[case["sourceEpoch"]], timedelta=True) == from_excel(case["target"], epochs[case["targetEpoch"]], timedelta=True)
    elif kind in ("number", "iso", "text", "boolean"):
        assert case["source"] == case["target"]
        if kind != "number":
            actual = datetime.fromisoformat(case["source"]) if kind == "iso" else case["source"]
            for epoch in (case["sourceEpoch"], case["targetEpoch"]):
                workbook = Workbook()
                workbook.epoch = epochs[epoch]
                workbook.iso_dates = True
                workbook.active["A1"] = actual
                data = BytesIO()
                workbook.save(data)
                data.seek(0)
                assert load_workbook(data).active["A1"].value == actual, case["id"]
    else:
        assert kind == "refuse" and case["reason"]
assert from_excel(59, WINDOWS_EPOCH) == from_excel(60, WINDOWS_EPOCH)
print(f"{len(cases)} cross-epoch behavior cases checked; openpyxl confirms 1900 serial 59/60 collapse")
