#!/usr/bin/env python3
"""🔮️ Independent stdlib second implementation of the schedule profile; checks the fixture, `--write` regenerates its expectations."""
import calendar, datetime, json, math, pathlib, sys

ROOT = pathlib.Path(__file__).resolve().parents[7]
FIXTURE = ROOT / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/📈️schedule-profile/🧪️tests/🧫️fixtures/🔣️.json"
REFERENCE_YEAR = 2025
DAYS = {"en": ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"], "de": ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"]}
MONTHS = {"en": ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], "de": ["Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sep.", "Okt.", "Nov.", "Dez."]}
NAMES = {"constants": ("Constant value profile", "Profil des konstanten Werts"), "daily": ("Daily profile", "Tagesprofil"), "weekly": ("Weekly profile", "Wochenprofil"), "annual": ("Annual profile", "Jahresprofil"), "time_series": ("Time series profile", "Zeitreihenprofil")}


def shown(value, language):
    rounded = math.copysign(math.floor(abs(value) * 1000 + 0.5) / 1000, value) + 0.0
    text = str(int(rounded)) if rounded == int(rounded) else repr(rounded)
    return text.replace(".", ",") if language == "de" else text


def by_id(schedules, family, identifier):
    return next((entry for entry in schedules[family] if entry["id"] == identifier), None)


def daily(schedules, identifier):
    entry = by_id(schedules, "daily", identifier)
    if entry is None:
        return [1.0] * 24
    values, limits = entry["hourly_values"], entry["limits"]
    return [min(max(v, limits["min"]), limits["max"]) for v in values] if limits and limits["min"] <= limits["max"] else list(values)


def on_date(schedules, annual, date):
    if [date.year, date.month, date.day] in annual["holiday_dates"] and annual["holiday_daily_schedule_id"] is not None:
        return daily(schedules, annual["holiday_daily_schedule_id"])
    for rule in annual["rules"]:
        start, end, at = (rule["start_month"], rule["start_day"]), (rule["end_month"], rule["end_day"]), (date.month, date.day)
        if (start <= at <= end) if start <= end else (at >= start or at <= end):
            return daily(schedules, rule["daily_schedule_id"])
    return daily(schedules, annual["default_daily_schedule_id"])


def runs(values):
    found = []
    for index, value in enumerate(values):
        if found and values[found[-1][0]] == value:
            found[-1][1] = index + 1
        else:
            found.append([index, index + 1])
    return found


def clock(values, language, prefix=""):
    return [[f"{prefix}{a:02d}:00–{b:02d}:00", shown(values[a], language)] for a, b in runs(values)]


def doubled(values):
    return [v for value in values for v in (value, value)]


def summary(values, probes):
    return {"count": len(values), "sum": round(math.fsum(values), 9), "probes": [[i, values[i]] for i in probes]}


def labels(schedules, family, identifier, language):
    hour = lambda h: f"{h:02d}:00–{h + 1:02d}:00"
    short = {"en": ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"], "de": ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"]}
    if family in ("constants", "daily"):
        values = [by_id(schedules, family, identifier)["value"]] * 24 if family == "constants" else daily(schedules, identifier)
        return [hour(h) for h in range(24) for _ in range(1 if min(values) >= 0 else 2)]
    if family == "weekly":
        return [f"{day} {hour(h)}" for day in short[language] for h in range(24) for _ in range(2)]
    if family == "annual":
        dates = by_id(schedules, family, identifier)["holiday_dates"]
        year = dates[0][0] if dates else REFERENCE_YEAR
        days = [datetime.date(year, 1, 1) + datetime.timedelta(days=n) for n in range(366 if calendar.isleap(year) else 365)]
        return [f"{d.day}. {MONTHS['de'][d.month - 1]}" if language == "de" else f"{MONTHS['en'][d.month - 1]} {d.day}" for d in days]
    entry = by_id(schedules, family, identifier)
    at = lambda i: shown(i * entry["timestep_seconds"] / 3600, language)
    return [f"{at(i)}–{at(i + 1)} h" for i in range(len(entry["values"])) for _ in range(2)]


def profile(schedules, family, identifier):
    result = {"missing": []}
    known = {entry["id"] for entry in schedules["daily"]}
    if family in ("constants", "daily"):
        values = [by_id(schedules, family, identifier)["value"]] * 24 if family == "constants" else daily(schedules, identifier)
        columns = min(values) >= 0
        drawn = values if columns else doubled(values)
        flat, kind = values, "columns" if columns else "lines"
        series = [summary(drawn, range(len(drawn)))]
        rows = {language: clock(values, language) for language in DAYS}
    elif family == "weekly":
        slots = by_id(schedules, family, identifier)["daily_schedule_ids"]
        week = [daily(schedules, slot) for slot in slots]
        flat, kind = [v for values in week for v in values], "lines"
        series = [summary(doubled(flat), [0, 47, 48, 65, 66, 287, 288, 335])]
        rows = {language: [row for name, values in zip(DAYS[language], week) for row in clock(values, language, name + " ")] for language in DAYS}
        result["missing"] = sorted(set(slots) - known)
    elif family == "annual":
        annual = by_id(schedules, family, identifier)
        year = annual["holiday_dates"][0][0] if annual["holiday_dates"] else REFERENCE_YEAR
        dates = [datetime.date(year, 1, 1) + datetime.timedelta(days=n) for n in range(366 if calendar.isleap(year) else 365)]
        days = [on_date(schedules, annual, date) for date in dates]
        flat, kind = [v for values in days for v in values], "lines"
        probes = sorted({0, len(dates) - 1, *(i for start, end in runs(days) for i in (start, end - 1))})
        series = [summary([pick(values) for values in days], probes) for pick in (max, lambda values: math.fsum(values) / 24, min)]
        rows = {}
        for language in DAYS:
            text = lambda d: f"{d.day}. {MONTHS['de'][d.month - 1]}" if language == "de" else f"{MONTHS['en'][d.month - 1]} {d.day}"
            rows[language] = []
            for start, end in runs(days):
                values = days[start]
                low, mean, high = (shown(v, language) for v in (min(values), math.fsum(values) / 24, max(values)))
                value = low if min(values) == max(values) else (f"Mittel {mean} ({low} bis {high})" if language == "de" else f"mean {mean} ({low} to {high})")
                rows[language].append([text(dates[start]) if end - start == 1 else f"{text(dates[start])} – {text(dates[end - 1])}", value])
        referenced = {rule["daily_schedule_id"] for rule in annual["rules"]} | {annual["default_daily_schedule_id"], annual["holiday_daily_schedule_id"]}
        result["missing"] = sorted(referenced - known - {None})
    else:
        entry = by_id(schedules, family, identifier)
        flat, kind = entry["values"], "lines"
        series = [summary(doubled(flat), range(len(flat) * 2))]
        hours = lambda i, language: shown(i * entry["timestep_seconds"] / 3600, language)
        rows = {language: [[f"{hours(a, language)}–{hours(b, language)} h", shown(flat[a], language)] for a, b in runs(flat)] for language in DAYS}
    result.update(kind=kind, series=series, range=[min(flat), round(math.fsum(flat) / len(flat), 9), max(flat)])
    for index, language in enumerate(("en", "de")):
        named = labels(schedules, family, identifier, language)
        probes = sorted({0, 1, len(named) // 2, len(named) - 1})
        result[language] = {"name": NAMES[family][index], "rows": rows[language], "at": [[i, named[i]] for i in probes]}
    return result


def main():
    law = json.loads(FIXTURE.read_text(encoding="utf-8"))
    failures = []
    for case in law["cases"]:
        expected = profile(law["schedules"], case["family"], case["id"])
        if "--write" in sys.argv:
            case["expected"] = expected
        elif case.get("expected") != expected:
            failures.append(f"{case['family']} {case['id']}")
    if "--write" in sys.argv:
        FIXTURE.write_text(json.dumps(law, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{len(law['cases'])} cases, {len(failures)} failures {failures}")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
