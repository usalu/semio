#!/usr/bin/env python3
"""🌦️ Compare EPW canonical semantics using Python's independent CSV reader."""
import csv
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXPECTED = json.loads((HERE / "portable-weather-fidelity.expected.json").read_text(encoding="utf-8"))
HEADERS = ("LOCATION", "DESIGN CONDITIONS", "TYPICAL/EXTREME PERIODS", "GROUND TEMPERATURES", "HOLIDAYS/DAYLIGHT SAVINGS", "COMMENTS 1", "COMMENTS 2", "DATA PERIODS")


def semantics(text):
    lines = text.splitlines()
    if len(lines) < 9 or any(not line for line in lines[:8]):
        raise ValueError("expected eight headers and at least one record")
    rows = list(csv.reader(lines, strict=True))
    if len(rows) != len(lines) or any(",".join(row) != line for row, line in zip(rows, lines)):
        raise ValueError("quoted or multiline fields are outside the natural codec contract")
    if any(not row or row[0] != name for row, name in zip(rows[:8], HEADERS)):
        raise ValueError("header order or keyword differs")
    if len(rows[0]) != 10:
        raise ValueError("LOCATION must contain nine values")
    period = rows[7]
    if len(period) < 3 or not period[1].isdigit() or not period[2].isdigit():
        raise ValueError("invalid period count or rate")
    count, rate = int(period[1]), int(period[2])
    if len(period) != 3 + count * 4 or count > sys.maxsize or rate > 4294967295:
        raise ValueError("invalid period shape or rate")
    records = [row for line, row in zip(lines[8:], rows[8:]) if line.strip()]
    if not records or any(len(row) != 35 for row in records):
        raise ValueError("records must have exactly 35 fields")
    return {"schema": EXPECTED["schema"], "location": rows[0][1:], "textHeaders": lines[1:7],
            "recordsPerHour": rate, "periods": [period[i:i + 4] for i in range(3, len(period), 4)], "records": records}


def check(path):
    actual = semantics(path.read_bytes().decode("utf-8"))
    for key in EXPECTED:
        if actual[key] != EXPECTED[key]:
            raise AssertionError(f"{path}: {key} differs: {actual[key]!r} != {EXPECTED[key]!r}")


def self_test():
    path = HERE / "portable-weather-fidelity.epw"
    text = path.read_bytes().decode("utf-8")
    check(path)
    lines = text.splitlines()
    row = lines[8].split(",")
    assert len(row) == len(set(row)) == 35
    for index in range(35):
        changed = row.copy()
        changed[index] += "X"
        variant = lines.copy()
        variant[8] = ",".join(changed)
        assert semantics("\n".join(variant)) != EXPECTED, f"field {index + 1} was ignored"
    for index in range(8):
        variant = lines.copy()
        if index == 7:
            variant[index] = variant[index].replace("Distinct Period", "Altered Period")
        else:
            variant[index] += "X"
        assert semantics("\n".join(variant)) != EXPECTED, f"header {index + 1} was ignored"
    assert semantics(text.replace("DATA PERIODS,01,01,", "DATA PERIODS,1,1,").replace("\n", "\r\n")) == EXPECTED
    try:
        semantics("\n".join(lines[:8] + [",".join(row[:-1])]))
    except ValueError:
        pass
    else:
        raise AssertionError("truncated record accepted")
    print("fixture, 35 field changes, 8 header changes, canonicalization and truncation: pass")


if __name__ == "__main__":
    if len(sys.argv) == 1:
        self_test()
    else:
        for name in sys.argv[1:]:
            check(Path(name))
            print(f"{name}: matches expected canonical semantics")
