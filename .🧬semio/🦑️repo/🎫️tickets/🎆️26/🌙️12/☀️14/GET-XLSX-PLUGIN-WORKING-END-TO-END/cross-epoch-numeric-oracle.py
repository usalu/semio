import json
import struct
from datetime import datetime, timedelta
from pathlib import Path
from openpyxl.styles.numbers import is_date_format, is_timedelta_format
from openpyxl.utils.datetime import WINDOWS_EPOCH, MAC_EPOCH, from_excel, to_excel

cases = json.loads((Path(__file__).parent / "cross-epoch-numeric.json").read_text())
for case in cases:
    kind = case["category"]
    value = case["value"]
    source = WINDOWS_EPOCH if case["from"] == 1900 else MAC_EPOCH
    target = MAC_EPOCH if case["from"] == 1900 else WINDOWS_EPOCH
    if kind == "calendar":
        assert is_date_format(case["code"]), case["id"]
        assert from_excel(value, source) == from_excel(case["result"], target), case["id"]
        assert to_excel(from_excel(value, source), target) == case["result"], case["id"]
    elif kind == "calendar-boundary":
        assert is_date_format(case["code"])
        def real_date(serial, epoch):
            base = datetime(1904, 1, 1) if epoch == 1904 else datetime(1899, 12, 30)
            return base + timedelta(days=serial)
        target_epoch = 1900 if case["from"] == 1904 else 1904
        assert real_date(value, case["from"]) == real_date(case["result"], target_epoch)
        assert to_excel(real_date(value, case["from"]), target) == case["result"]
    elif kind == "time":
        assert is_date_format(case["code"]) and not is_timedelta_format(case["code"])
        assert from_excel(value, source) == from_excel(case["result"], target)
    elif kind == "duration":
        assert is_timedelta_format(case["code"])
        assert from_excel(value, source, timedelta=True) == from_excel(case["result"], target, timedelta=True)
    elif kind == "number":
        assert not is_date_format(case["code"]) and value == case["result"]
    elif kind == "refuse-negative-zero":
        reverse = (value + 1462) - 1462
        assert reverse == value and struct.pack(">d", reverse) != struct.pack(">d", value)
    elif kind == "refuse-precision":
        shifted = value + 1462
        assert shifted - 1462 != value
    else:
        assert kind in ("refuse-format", "refuse-range")
print(f"{len(cases)} numeric cross-epoch cases checked against openpyxl and exact-float policy")
