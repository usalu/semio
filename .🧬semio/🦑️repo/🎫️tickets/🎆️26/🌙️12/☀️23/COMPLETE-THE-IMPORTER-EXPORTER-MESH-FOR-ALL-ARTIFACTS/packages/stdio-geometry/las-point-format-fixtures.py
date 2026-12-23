#!/usr/bin/env python3
"""Writes the LAS 1.2-1.4 point format 0-10 fixtures (argument: the target .json) straight from the LAS 1.4 R15 tables."""
import json, struct, sys

SIZES = [20, 28, 26, 34, 57, 63, 30, 36, 38, 59, 67]

def text(value, width):
    return value.encode().ljust(width, b"\0")

def point(fmt, i):
    expected = {"x": 1.25 + i, "y": -2.5 + i, "z": 0.75 * i, "intensity": 500 + i, "returnNumber": 2 + i, "numberOfReturns": 4 + i, "scanDirection": i == 0, "edgeOfFlightLine": i == 1, "classification": 2 + i, "scanAngle": -12 + 24 * i, "userData": 7 + i, "pointSourceId": 900 + i, "gpsTime": 1000.5 + i if fmt in (1, 3, 4, 5) or fmt >= 6 else None, "rgb": [100 + i, 200 + i, 300 + i] if fmt in (2, 3, 5, 7, 8, 10) else None}
    record = struct.pack("<iiiH", round(expected["x"] / 0.01), round(expected["y"] / 0.01), round(expected["z"] / 0.01), expected["intensity"])
    line = (expected["scanDirection"] << 6) | (expected["edgeOfFlightLine"] << 7)
    color = struct.pack("<HHH", *expected["rgb"]) if expected["rgb"] else b""
    time = struct.pack("<d", expected["gpsTime"]) if expected["gpsTime"] is not None else b""
    if fmt < 6:
        record += struct.pack("<BBbBH", expected["returnNumber"] | (expected["numberOfReturns"] << 3) | line, expected["classification"], expected["scanAngle"], expected["userData"], expected["pointSourceId"]) + time + color
    else:
        record += struct.pack("<BBBBhH", expected["returnNumber"] | (expected["numberOfReturns"] << 4), line, expected["classification"], expected["userData"], round(expected["scanAngle"] / 0.006), expected["pointSourceId"]) + time + color
        if fmt in (8, 10):
            record += struct.pack("<H", 4000 + i)
    if fmt in (4, 5, 9, 10):
        record += struct.pack("<BQIffff", 1, 60 + i, 16, 0.5, 0.0, 0.0, 1.0)
    assert len(record) == SIZES[fmt], (fmt, len(record))
    return record, expected

def vlr(user, record_id, data, wide=False):
    return struct.pack("<H", 0) + text(user, 16) + struct.pack("<HQ" if wide else "<HH", record_id, len(data)) + text("fixture", 32) + data

def las(minor, fmt, extra=0, evlr=False, compressed=False):
    size = {2: 227, 3: 235, 4: 375}[minor]
    records, expected = zip(*(point(fmt, i) for i in range(2)))
    records = [record + bytes([0xEE] * extra) for record in records]
    vlrs = [vlr("LASF_Projection", 2112, b"WKT\0")] + ([vlr("LASF_Spec", 4, bytes(192))] if extra else [])
    offset = size + sum(map(len, vlrs))
    body = b"".join(records)
    tail = vlr("semio", 9, b"after points", wide=True) if evlr else b""
    head = bytearray(size)
    head[0:4] = b"LASF"
    struct.pack_into("<H", head, 6, 16 if fmt >= 6 else 0)
    head[24], head[25] = 1, minor
    head[26:58] = text("fixture", 32)
    head[58:90] = text("semio", 32)
    struct.pack_into("<HHHII", head, 90, 1, 2026, size, offset, len(vlrs))
    struct.pack_into("<BHI", head, 104, fmt | (0x80 if compressed else 0), SIZES[fmt] + extra, 0 if fmt >= 6 else len(records))
    struct.pack_into("<12d", head, 131, 0.01, 0.01, 0.01, 0.0, 0.0, 0.0, 2.25, 1.25, -1.5, -2.5, 0.75, 0.0)
    if minor >= 3:
        struct.pack_into("<Q", head, 227, 0)
    if minor >= 4:
        struct.pack_into("<QIQ", head, 235, offset + len(body) if evlr else 0, 1 if evlr else 0, len(records))
        struct.pack_into("<Q", head, 255 + 8, 2)
    return bytes(head) + b"".join(vlrs) + body + tail, list(expected)

def case(name, notices, minor, fmt, **kwargs):
    data, expected = las(minor, fmt, **kwargs)
    return {"name": name, "version": f"1.{minor}", "pointFormat": fmt, "extraBytes": kwargs.get("extra", 0), "notices": notices, "points": expected, "hex": data.hex()}

waveform = "las.points.waveform"
infrared = "las.points.nearInfrared"
cases = [case(f"format {fmt}", ([infrared] if fmt in (8, 10) else []) + ([waveform] if fmt in (4, 5, 9, 10) else []), 2 if fmt < 4 else 3 if fmt < 6 else 4, fmt) for fmt in range(11)]
cases.append(case("extra bytes", ["las.points.extraBytes"], 4, 6, extra=3))
cases.append(case("extended variable length record", ["las.vlr.extended"], 4, 7, evlr=True))
laz, _ = las(2, 1, compressed=True)
json.dump({"cases": cases, "compressed": laz.hex()}, open(sys.argv[1], "w"), indent=1)
