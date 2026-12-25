"""🐍️ Independent second implementation of the chart readout: derives the records, pointer picks and keyboard walks of
the shared fixture from its inputs. Run without arguments to check the fixture, with --write to rewrite it."""
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]


def find(*names):
    directory = ROOT
    for name in names:
        directory = next(entry for entry in directory.iterdir() if entry.name.lstrip("".join(c for c in entry.name if not c.isascii())) == name)
    return directory


FIXTURE = find("framework", "products", "os", "modules", "plugin", "window-kits", "chart", "readout", "tests", "fixtures") / "\U0001F523\uFE0F.json"


def nice_step(span):
    raw = max(abs(span), 1e-12) / 5
    magnitude = 10 ** math.floor(math.log10(raw))
    return next((f * magnitude for f in (1, 2, 5, 10) if f * magnitude >= raw * 0.999), 10 * magnitude)


def value_range(kind, series, samples):
    if kind == "columns":
        low, high = 0.0, max([0.0] + [sum(max(s["values"][i], 0) for s in series if i < len(s["values"])) for i in range(samples)])
    else:
        values = [v for s in series for v in s["values"]]
        if not values:
            return 0.0, 1.0
        low, high = min(values), max(values)
    if high - low < 1e-9:
        low, high = min(low, 0.0), max(low, 0.0) + 1
    step = nice_step(high - low)
    return math.floor(low / step) * step, math.ceil(high / step) * step


def wording(value, unit, german):
    decimals = 0 if value == 0 else int(min(max(3 - math.floor(math.log10(abs(value))), 0), 6))
    text = f"{value:.{decimals}f}"
    if "." in text:
        text = text.rstrip("0").rstrip(".")
    if german:
        text = text.replace(".", ",")
    return f"{text} {unit}" if unit else text


def pixel(value):
    scaled = value * 10
    return float(math.copysign(math.floor(abs(scaled) + 0.5), scaled) / 10)


def records(chart):
    series, german, kind = chart["series"][:8], chart["locale"] == "de", chart["kind"]
    samples = max((len(s["values"]) for s in chart["series"]), default=0)
    top = 34 + (18 * math.ceil(len(series) / 3) if len(series) > 1 else 0)
    left, right, bottom = 64.0, chart["width"] - 16, chart["height"] - 44
    low, high = value_range(kind, chart["series"], samples)
    unit = chart["yTitle"].rsplit("[", 1)[1][:-1] if chart["yTitle"].endswith("]") else ""
    x_of = (lambda i: left + (i + 0.5) * (right - left) / samples) if kind == "columns" else (lambda i: left + i / max(samples - 1, 1) * (right - left))
    y_of = lambda v: bottom - (v - low) / (high - low) * (bottom - top)
    floors = [0.0] * samples
    found = []
    for index, row in enumerate(series):
        points, spans = [], []
        for position, value in enumerate(row["values"]):
            if kind == "columns":
                floor = floors[position]
                floors[position] += max(value, 0)
                upper, lower = y_of(floors[position]), y_of(floor)
            else:
                upper = lower = y_of(value)
            at, worded = chart["at"][position], wording(value, unit, german)
            if points and points[-1][3:] == [at, worded]:
                spans[-1][1] = position
            else:
                spans.append([position, position])
                points.append([0.0, pixel(upper), pixel(lower), at, worded])
        for point, (first, last) in zip(points, spans):
            point[0] = pixel(x_of((first + last) / 2))
        if points:
            found.append({"id": f"readout-{index}", "role": "meta", "chartSeries": {"name": row["name"], "points": points}})
    if not found:
        return found
    name, many = chart["name"], len(found) > 1
    label = f"Werte des Diagramms „{name}“" if german else f"Values of chart “{name}”"
    if german:
        hint = "Pfeiltasten links und rechts wechseln die Werte, " + ("oben und unten die Datenreihen, " if many else "") + "Escape schließt."
    else:
        hint = "Left and right arrows move between values, " + ("up and down arrows between data series, " if many else "") + "Escape closes."
    head = {"id": "readout", "role": "meta", "hover": False, "chartReadout": {"plot": [pixel(left), pixel(top), pixel(right), pixel(bottom)], "label": label, "hint": hint}}
    return [head] + found


def nearest(found, x, y):
    left, top, right, bottom = found[0]["chartReadout"]["plot"]
    if not (left - 12 <= x <= right + 12 and top - 12 <= y <= bottom + 12):
        return None
    candidates = []
    for series, record in enumerate(found[1:]):
        points = record["chartSeries"]["points"]
        point = min(range(len(points)), key=lambda i: (abs(points[i][0] - x), i))
        px, high, low = points[point][:3]
        candidates.append((max(high - y, y - low, 0), abs(px - x), series, point))
    _, _, series, point = min(candidates)
    return {"series": series, "point": point}


def sentence(found, cursor):
    series = found[cursor["series"] + 1]["chartSeries"]
    _, _, _, at, value = series["points"][cursor["point"]]
    return f"{series['name']}, {at}: {value}" if len(found) > 2 else f"{at}: {value}"


def walk(found, keys):
    series = [r["chartSeries"]["points"] for r in found[1:]]
    cursor, seen = None, []
    for stroke in keys:
        key, large = stroke.removeprefix("Shift+"), 10 if stroke.startswith("Shift+") else 1
        along = {"ArrowLeft": -large, "ArrowRight": large, "PageDown": -10, "PageUp": 10, "Home": -10 ** 9, "End": 10 ** 9}
        across = {"ArrowUp": 1, "ArrowDown": -1}
        if key == "Escape":
            seen.append(None if cursor else "ignored")
            cursor = None
            continue
        if key not in along and key not in across:
            seen.append("ignored")
            continue
        if cursor is None:
            cursor = {"series": 0, "point": len(series[0]) - 1 if key == "End" else 0}
        elif key in along or len(series) == 1:
            stride = along.get(key, across.get(key))
            cursor = {"series": cursor["series"], "point": min(max(cursor["point"] + stride, 0), len(series[cursor["series"]]) - 1)}
        else:
            target = min(max(cursor["series"] + across[key], 0), len(series) - 1)
            x = series[cursor["series"]][cursor["point"]][0]
            point = cursor["point"] if target == cursor["series"] else min(range(len(series[target])), key=lambda i: (abs(series[target][i][0] - x), i))
            cursor = {"series": target, "point": point}
        seen.append(dict(cursor))
    return seen


INPUTS = [
    ("monthly-columns-de", {"kind": "columns", "name": "Monatlicher Verbrauch", "yTitle": "Energie [kWh]", "locale": "de", "width": 640.0, "height": 320.0, "at": ["Jan", "Feb", "Mär"],
                            "series": [{"name": "Heizen", "values": [40.0, 25.5, 0.0]}, {"name": "Kühlen", "values": [0.0, 12.345, 60.0]}]}),
    ("hourly-line-en", {"kind": "lines", "name": "Cooling load", "yTitle": "Cooling load [kW]", "locale": "en", "width": 640.0, "height": 320.0, "at": ["1 Jan 01:00", "1 Jan 02:00", "1 Jan 03:00", "1 Jan 04:00", "1 Jan 05:00"],
                        "series": [{"name": "Cooling load [kW]", "values": [-7.5, 3.0, 21.25, 0.002345, 12345.6]}]}),
    ("step-line-en", {"kind": "lines", "name": "Time series profile", "yTitle": "Value", "locale": "en", "width": 360.0, "height": 300.0, "at": ["0–1 h", "0–1 h", "1–2 h", "1–2 h"],
                      "series": [{"name": "Profile", "values": [1.0, 1.0, 0.5, 0.5]}]}),
]
POINTERS = [("monthly-columns-de", [160, 250]), ("monthly-columns-de", [350, 60]), ("monthly-columns-de", [540, 200]), ("monthly-columns-de", [10, 10]),
            ("hourly-line-en", [64, 270]), ("hourly-line-en", [300, 100]), ("hourly-line-en", [636, 40]), ("hourly-line-en", [700, 150])]
KEYS = [("monthly-columns-de", ["Enter", "Escape", "ArrowRight", "ArrowRight", "ArrowUp", "ArrowRight", "ArrowRight", "ArrowDown", "Home", "End", "ArrowUp", "Escape"]),
        ("hourly-line-en", ["End", "ArrowLeft", "ArrowUp", "ArrowDown", "Shift+ArrowLeft", "PageUp", "Tab"])]


def build():
    charts = [{"case": case, "input": chart, "records": records(chart)} for case, chart in INPUTS]
    by = {c["case"]: c["records"] for c in charts}
    pointer = []
    for chart, at in POINTERS:
        cursor = nearest(by[chart], *at)
        pointer.append({"chart": chart, "at": at, "cursor": cursor, "sentence": sentence(by[chart], cursor) if cursor else None})
    return {"quiet": {"id": "chart", "role": "meta", "hover": False}, "charts": charts, "pointer": pointer, "keyboard": [{"chart": chart, "keys": keys, "cursors": walk(by[chart], keys)} for chart, keys in KEYS]}


if "--write" in sys.argv:
    FIXTURE.write_text(json.dumps(build(), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
elif json.loads(FIXTURE.read_text(encoding="utf-8")) != build():
    sys.exit("chart readout fixture differs from the second implementation")
for case in build()["pointer"]:
    print(case["chart"], case["at"], case["sentence"])
