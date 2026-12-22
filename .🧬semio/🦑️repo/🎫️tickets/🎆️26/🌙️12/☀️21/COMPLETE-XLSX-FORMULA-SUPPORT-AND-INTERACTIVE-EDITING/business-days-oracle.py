"""Validate workday fixtures with independent NumPy calendar arithmetic."""
from datetime import date, timedelta
import json
from pathlib import Path
import re
import sys
import numpy as np

def as_date(serial: int) -> str:
    return str(date(1899, 12, 30) + timedelta(days=serial))

def tokens(formula: str):
    return re.findall(r'("[^"]*"|\{[^}]*\}|-?\d+(?:\.\d+)?)', formula)

def calendar(args, extended):
    weekend = args[2] if extended and len(args) > 2 else "1"
    if weekend.startswith('"'):
        mask = weekend[1:-1]
        if len(mask) != 7 or set(mask) - {"0", "1"}:
            raise ValueError("#VALUE!")
        mask = ["1" if ch == "0" else "0" for ch in mask]
    else:
        modes = {1:(5,6),2:(6,0),3:(0,1),4:(1,2),5:(2,3),6:(3,4),7:(4,5),
                 11:(6,),12:(0,),13:(1,),14:(2,),15:(3,),16:(4,),17:(5,)}
        mode = int(weekend)
        if mode not in modes:
            raise ValueError("#NUM!")
        mask = ["0" if day in modes[mode] else "1" for day in range(7)]
    position = 3 if extended else 2
    holidays = [as_date(int(i)) for i in re.findall(r"\d+",args[position])] if len(args) > position else []
    return "".join(mask), holidays

def result(formula):
    args = tokens(formula)
    start, second = map(lambda value: int(float(value)), args[:2])
    mask, holidays = calendar(args, ".INTL(" in formula)
    if formula.startswith("NETWORKDAYS"):
        if "1" not in mask: return 0
        low, high = sorted([start, second])
        count = np.busday_count(as_date(low), as_date(high+1), weekmask=mask, holidays=holidays)
        return int(count) if start <= second else -int(count)
    if "1" not in mask: return "#VALUE!"
    if second == 0: return start
    if start <= 61 and start + second < 0: return "#NUM!"
    active = np.is_busday(as_date(start), weekmask=mask, holidays=holidays)
    offset = second if active else second - int(np.sign(second))
    when = np.busday_offset(as_date(start), offset, roll="forward" if second > 0 else "backward", weekmask=mask, holidays=holidays)
    return int((when - np.datetime64("1899-12-30")).astype("int64"))

checks = json.loads(Path(sys.argv[1]).read_text())
for row in checks:
    try:
        actual = result(row["formula"])
    except ValueError as error:
        actual = str(error)
    assert actual == row["result"], (row["formula"], actual, row["result"])
print(f"{len(checks)} calendar results verified against NumPy")
