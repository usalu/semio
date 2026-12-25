"""🔎️ Independent stdlib oracle for the sizing and setpoint-hour table fixtures. Run: python3 -I <this file>."""
import csv
import datetime
import io
import json
import re
from pathlib import Path

ENERGY = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🔋️energy"
REPORT = ENERGY / "🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report"
LEDGER = ENERGY / "🔨️modules/⚡️simulation/⚙️engine/🧾️results/📒️ledger"
MONTHS = {"en": "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(), "de": "Jan Feb Mär Apr Mai Jun Jul Aug Sep Okt Nov Dez".split()}


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def number(value, decimals, locale):
    text = f"{value:.{decimals}f}"
    return text.replace(".", ",") if locale == "de" else text


def engine_texts(module):
    source = (LEDGER / module / "🦀️.rs").read_text(encoding="utf-8")
    return {key: {"en": en, "de": de} for key, en, de in re.findall(r'\("([a-z-]+)", "([^"]*)", "([^"]*)"\)', source)}


def when(start, hour, locale):
    date = datetime.date(*start) + datetime.timedelta(days=hour // 24)
    return f"{date.day} {MONTHS[locale][date.month - 1]} {hour % 24 + 1:02d}:00"


def check(label, actual, expected):
    assert actual == expected, f"{label}: {actual!r} != {expected!r}"


sizing, texts = load(REPORT / "📐️sizing/🧪️tests/🧫️fixtures/🔣️.json"), engine_texts("📐️sizing-basis")
for locale in ("en", "de"):
    expected = sizing["expected"][locale]
    check("sizing headers", [expected["columns"][i] for i in (1, 2, 5, 6)], [texts[f"sizing-{key}"][locale] for key in ("heating-load", "heating-flow", "cooling-load", "cooling-flow")])
    rows = []
    for zone in sizing["zones"]:
        row = [zone["name"]]
        for load_name in ("heating", "cooling"):
            watts, hour = zone[f"{load_name}Peak"]
            row += [number(zone["sizing"][load_name][0], 0, locale), number(zone["sizing"][load_name][1], 3, locale)] if zone["sizing"] else ["–", "–"]
            row += [number(watts, 0, locale), when(sizing["start"], hour, locale)] if watts > 0 else ["–", "–"]
        rows.append(row)
    check("sizing rows", rows, expected["rows"])
    check("estimate note", expected["notes"][0], texts["sizing-estimate"][locale])
    assert expected["notes"][1].startswith(texts["sizing-default-conditions"][locale])
    for note, side in zip(expected["notes"][2:4], ("heating", "cooling")):
        day = sizing["basis"][side]
        assert note.endswith(f"{day['name']}, {day['day']} {MONTHS[locale][day['month'] - 1]}, {number(day['dryBulbMaxC'], 1, locale)} °C"), note
    buffer = io.StringIO()
    csv.writer(buffer).writerows(expected["rows"])
    check("csv round trip", list(csv.reader(io.StringIO(buffer.getvalue()))), expected["rows"])

comfort, texts = load(REPORT / "🎯️setpoint-hours/🧪️tests/🧫️fixtures/🔣️.json"), engine_texts("🎯️setpoint-band")
ORDER = ("comfort", "warm", "cold", "belowHeating", "undeliveredHeating", "aboveCooling", "undeliveredCooling", "above32", "below10")
for locale in ("en", "de"):
    expected = comfort["expected"][locale]
    check("setpoint headers", [expected["columns"][4], expected["columns"][6]], [texts["setpoint-below-heating"][locale], texts["setpoint-above-cooling"][locale]])
    rows = [[zone["name"]] + [str(zone[key]) for key in ORDER] + [number(zone[key], 1, locale) for key in ("minimumC", "maximumC")] for zone in comfort["zones"]]
    check("comfort rows", rows, expected["rows"])
    check("column count", len(expected["columns"]), len(rows[0]))

print("sizing and setpoint-hour fixtures agree")
