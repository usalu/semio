"""Independent second reading of the embedded weather block: extracts, refuses, lays out and deflates EPW columns with the
standard library only. `--write` regenerates the fixture; without it the committed fixture is verified."""

import base64
import hashlib
import json
import pathlib
import sys
import zlib
from decimal import Decimal, InvalidOperation

ROOT = pathlib.Path(__file__).resolve()
while not (ROOT / "✏️s").is_dir():
    ROOT = ROOT.parent
ENERGY = ROOT / "✏️s/🔌️plugins/🔋️energy"
EMBEDDED = ENERGY / "🧩️extensions/🌦️epw/📎️embedded"
FIXTURE = EMBEDDED / "🧪️tests/🧫️fixtures/🔣️.json"
DENVER = ENERGY / "🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw"
SCHEMA = json.loads((EMBEDDED / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
COLUMNS = SCHEMA["x-semio-columns"]["list"]
MONTH_DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


class Refused(Exception):
    def __init__(self, code):
        super().__init__(code)
        self.code = "energy.weather." + code


def scaled(text, scale):
    text = text.strip()
    if not text or any(c not in "+-.0123456789" for c in text):
        raise Refused("number")
    try:
        value = Decimal(text).scaleb(scale)
    except InvalidOperation:
        raise Refused("number")
    if value != value.to_integral_value():
        raise Refused("precision")
    return int(value)


def month_days(year, month):
    leap = year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
    return MONTH_DAYS[month - 1] + (1 if month == 2 and leap else 0)


def follows(previous, current, actual):
    py, pm, pd, ph = previous
    cy, cm, cd, ch = current
    if ph < 24:
        return (cm, cd, ch) == (pm, pd, ph + 1) and (not actual or cy == py)
    last = month_days(py, pm)
    year, month, day = (py, pm, pd + 1) if pd < last else (py, pm + 1, 1) if pm < 12 else (py + 1, 1, 1)
    return (cm, cd, ch) == (month, day, 1) and (not actual or cy == year)


def extract(text):
    lines = text.lstrip("\ufeff").split("\n")
    header = [line.rstrip("\r") for line in lines[:8]]
    rows = [line.rstrip("\r") for line in lines[8:] if line.strip()]
    if not rows:
        raise Refused("no-records")
    periods = header[7].split(",")
    if int(periods[2]) != 1:
        raise Refused("sub-hourly")
    actual = periods[5].count("/") == 2
    values = [[] for _ in COLUMNS]
    previous = None
    for index, row in enumerate(rows):
        if index >= 8784:
            raise Refused("too-many-hours")
        fields = row.split(",")
        if len(fields) != 35:
            raise Refused("record")
        taken = []
        for column in COLUMNS:
            value = scaled(fields[column["epwColumn"] - 1], column["scale"])
            if "missing" in column and value >= column["missing"]:
                raise Refused("missing-value")
            if not -(1 << (8 * column["bytes"] - 1)) <= value < (1 << (8 * column["bytes"] - 1)):
                raise Refused("range")
            taken.append(value)
        current = tuple(taken[:4])
        year, month, day, hour = current
        if not (1 <= month <= 12 and 1 <= day <= month_days(year, month) and 1 <= hour <= 24 and taken[4] in (0, 60)):
            raise Refused("order")
        if previous is None and hour != 1:
            raise Refused("order")
        if previous is not None and not follows(previous, current, actual):
            raise Refused("order")
        previous = current
        for stored, value in zip(values, taken):
            stored.append(value)
    if len(rows) % 24:
        raise Refused("partial-day")
    location = [field.strip() for field in header[0].split(",")]
    station = {"city": location[1], "latitude": location[6], "longitude": location[7], "timeZone": location[8], "elevation": location[9], "calendar": "actualDates" if actual else "typicalYear"}
    return station, values


def column_bytes(column, stored):
    packed = [value.to_bytes(column["bytes"], "little", signed=True) for value in stored]
    return b"".join(bytes(word[plane] for word in packed) for plane in range(column["bytes"]))


def layout(values):
    return b"".join(column_bytes(column, stored) for column, stored in zip(COLUMNS, values))


def noise(length, seed=1):
    """Incompressible bytes of a linear congruential generator, the worst case of any column."""
    out = bytearray()
    for _ in range(length):
        seed = (seed * 1103515245 + 12345) & 0xFFFFFFFF
        out.append(seed >> 24)
    return bytes(out)


def framework_deflate_length(raw):
    """Length of the stream `semio_framework_deflate::deflate` writes: fixed Huffman, chain 4, nice 8, insert 4, skip 6."""
    length_base = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258]
    length_extra = [0] * 8 + [1] * 4 + [2] * 4 + [3] * 4 + [4] * 4 + [5] * 4 + [0]
    distance_base = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577]
    distance_extra = [0, 0, 0, 0] + [bits for bits in range(1, 14) for _ in range(2)]
    size, bits, head, previous = len(raw), 3, {}, [None] * len(raw)

    def slot(at):
        return (((raw[at] | raw[at + 1] << 8 | raw[at + 2] << 16) * 2654435761) & 0xFFFFFFFF) >> 17

    def insert(at):
        if at + 3 <= size:
            key = slot(at)
            previous[at] = head.get(key)
            head[key] = at

    at = misses = skip = 0
    while at < size:
        best = distance = 0
        skipping = skip > 0
        if not skipping and at + 3 <= size:
            candidate, chain = head.get(slot(at)), 0
            while candidate is not None and chain < 4 and at - candidate <= 32768:
                limit, run = min(size - at, 258), 0
                while run < limit and raw[candidate + run] == raw[at + run]:
                    run += 1
                if run > best:
                    best, distance = run, at - candidate
                if best >= 8:
                    break
                candidate, chain = previous[candidate], chain + 1
        if best >= 3:
            length = max(k for k in range(29) if best >= length_base[k])
            code = max(k for k in range(30) if distance >= distance_base[k])
            bits += (7 if 257 + length < 280 else 8) + length_extra[length] + 5 + distance_extra[code]
            misses = skip = 0
            end = at + best
            until = at + 1 if best > 4 else end
            while at < end:
                if at < until:
                    insert(at)
                at += 1
        else:
            bits += 8 if raw[at] < 144 else 9
            misses += 1
            if skipping:
                skip -= 1
            else:
                insert(at)
                skip = misses >> 6
            at += 1
    return (bits + 7 + 7) // 8


def raw_deflate(raw):
    packer = zlib.compressobj(9, zlib.DEFLATED, -15)
    return packer.compress(raw) + packer.flush()


def file_of(case):
    denver = DENVER.read_text(encoding="utf-8").splitlines()
    header, template = denver[:8], denver[8].split(",")
    periods = header[7].split(",")
    periods[2] = str(case.get("recordsPerHour", 1))
    if case.get("actualDates"):
        periods[5], periods[6] = "2024/2/28", "2024/3/1"
    header[7] = ",".join(periods)
    rows = []
    for year, month, day in case["days"]:
        for hour in range(1, 25):
            fields = list(template)
            fields[0:4] = [str(year), str(month), str(day), str(hour)]
            fields[6] = f"{(hour - 12) / 10 - 0.0:.1f}"
            rows.append(fields)
    for edit in case.get("edits", []):
        rows[edit["row"] - 1][edit["column"] - 1] = edit["value"]
    for row in sorted(case.get("drop", []), reverse=True):
        del rows[row - 1]
    return "\r\n".join(header + [",".join(row) for row in rows]) + "\r\n"


def edited(column, value, row=3):
    return {"days": [[1995, 1, 1]], "edits": [{"row": row, "column": column, "value": value}]}


CASES = {
    "one-day": {"days": [[1995, 1, 1]]},
    "leap-day": {"days": [[1996, 2, 28], [1996, 2, 29], [1996, 3, 1]]},
    "leap-actual-dates": {"actualDates": True, "days": [[2024, 2, 28], [2024, 2, 29], [2024, 3, 1]]},
    "leap-day-missing-in-actual-dates": {"actualDates": True, "days": [[2024, 2, 28], [2024, 3, 1]]},
    "coarse-decimals": edited(7, "4"),
    "trailing-zero-decimals": edited(10, "83200.0"),
    "missing-precipitation-is-kept": edited(34, "999"),
    "sub-hourly": {"recordsPerHour": 4, "days": [[1995, 1, 1]]},
    "missing-dry-bulb": edited(7, "99.9"),
    "missing-pressure": edited(10, "999999"),
    "missing-infrared": edited(13, "9999"),
    "rounded-dry-bulb": edited(7, "1.25"),
    "rounded-pressure": edited(10, "83200.5"),
    "not-a-number": edited(9, "n/a"),
    "out-of-range": edited(15, "-40000"),
    "swapped-hours": {"days": [[1995, 1, 1]], "edits": [{"row": 2, "column": 4, "value": "3"}, {"row": 3, "column": 4, "value": "2"}]},
    "gap": {"days": [[1995, 1, 1]], "drop": [5]},
    "starts-late": {"days": [[1995, 1, 1]], "drop": [1]},
    "partial-day": {"days": [[1995, 1, 1]], "drop": [24]},
}


def expected(case):
    text = file_of(case)
    try:
        station, values = extract(text)
    except Refused as refused:
        return {"file": text, "code": refused.code}
    raw = layout(values)
    return {"file": text, "station": station, "hours": len(values[0]), "sourceSha256": hashlib.sha256(text.encode()).hexdigest(), "columnsSha256": hashlib.sha256(raw).hexdigest(), "columns": values}


def build():
    cases = {name: expected(case) for name, case in CASES.items()}
    interop = cases["one-day"]
    station, values = extract(DENVER.read_text(encoding="utf-8"))
    raw = layout(values)
    stored = [framework_deflate_length(column_bytes(column, kept)) for column, kept in zip(COLUMNS, values)]
    return {
        "cases": cases,
        "zlib": {"case": "one-day", "columns": [base64.b64encode(raw_deflate(column_bytes(column, kept))).decode() for column, kept in zip(COLUMNS, interop["columns"])]},
        "worstCase": {"hours": 8784, "limit": 65536, "columns": [{"rawBytes": 8784 * width, "storedBytes": framework_deflate_length(noise(8784 * width))} for width in (2, 4)]},
        "denver": {
            "station": station,
            "hours": len(values[0]),
            "rawBytes": len(raw),
            "storedBytes": sum(stored),
            "zlibBytes": sum(len(raw_deflate(column_bytes(column, kept))) for column, kept in zip(COLUMNS, values)),
            "sourceSha256": hashlib.sha256(DENVER.read_bytes()).hexdigest(),
            "columnsSha256": hashlib.sha256(raw).hexdigest(),
            "columns": [{"name": column["name"], "storedBytes": size, "sum": sum(kept), "minimum": min(kept), "maximum": max(kept)} for column, kept, size in zip(COLUMNS, values, stored)],
        },
    }


if __name__ == "__main__":
    built = build()
    if "--write" in sys.argv:
        FIXTURE.write_text(json.dumps(built, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    committed = json.loads(FIXTURE.read_text(encoding="utf-8"))
    def inflated(block):
        return [zlib.decompress(base64.b64decode(column), -15) for column in block["columns"]]

    differing = [key for key in built if built[key] != committed.get(key) and not (key == "zlib" and inflated(committed[key]) == inflated(built[key]))]
    for name, case in built["cases"].items():
        print(name, case.get("code", f"accepted {case.get('hours')} h"))
    print({key: built["denver"][key] for key in ("hours", "rawBytes", "storedBytes", "zlibBytes")})
    print("denver columns", {column["name"]: column["storedBytes"] for column in built["denver"]["columns"]})
    print("worst case", built["worstCase"]["columns"], "limit", built["worstCase"]["limit"])
    if differing:
        sys.exit(f"fixture differs in {differing}")
    print("fixture verified")
