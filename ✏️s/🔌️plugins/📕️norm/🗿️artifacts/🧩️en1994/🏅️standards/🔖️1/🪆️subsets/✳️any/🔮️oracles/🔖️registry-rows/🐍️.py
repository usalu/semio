"""🔖️ Numbers of the EN 1994 registry rows for the oracles, read from the JSON itself: one number, or a table written as `name value …; name value …`."""

import functools
import json
import pathlib


@functools.lru_cache(maxsize=1)
def entries():
    """📚️ The registry by row id."""
    path = next(p / "⚖️compliance" / "📜️annex-and-tables" / "🔖️ndp" / "🔣️.json" for p in pathlib.Path(__file__).resolve().parents if p.name == "📕️norm")
    return {entry["id"]: entry for entry in json.loads(path.read_text(encoding="utf-8"))["entries"]}


def table(row, annex="en"):
    """🧾️ The named value lists of a table row."""
    text = entries()[f"ndp.en1994.{row}"]["naDe" if annex == "de" else "recommended"]
    return {name: [float(value) for value in values] for name, *values in (part.split() for part in text.split(";"))}


def value(row, name, annex="en"):
    """🔢️ The single value under `name` of a table row."""
    (number,) = table(row, annex)[name]
    return number


def number(row, annex="en"):
    """🔢️ The number of a row with one value."""
    return float(entries()[f"ndp.en1994.{row}"]["naDe" if annex == "de" else "recommended"])
