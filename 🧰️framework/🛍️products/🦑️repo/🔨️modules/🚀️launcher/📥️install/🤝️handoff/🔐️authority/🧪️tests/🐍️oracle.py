"""🐍️ Independent oracle of the seed's registry authority projection: Python's own JSON parser, never the Rust or JavaScript code under test.

`python3 -I 🐍️oracle.py` fails with the diff when the shared vectors in `🔣️.json` differ from what this file computes; `SEMIO_FIXTURES_UPDATE=1` regenerates them.
"""

import json
import sys
from pathlib import Path
import importlib.util
import pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

DEPTH = 32
HERE = Path(__file__).resolve().parent


class Refused(Exception):
    pass


class Loose(str):
    """A number that is not a plain integer: legal JSON, but never authority."""


def refuse(_token):
    raise Refused


def pairs(items):
    keys = [key for key, _ in items]
    if len(keys) != len(set(keys)):
        raise Refused
    return dict(items)


def integer(token):
    return Loose(token) if token == "-0" else int(token)


def walk(value, depth=0):
    if depth > DEPTH:
        raise Refused
    if isinstance(value, str) and not isinstance(value, Loose):
        if any(0xD800 <= ord(character) < 0xE000 for character in value):
            raise Refused
    elif isinstance(value, list):
        for item in value:
            walk(item, depth + 1)
    elif isinstance(value, dict):
        for key, item in value.items():
            walk(key, depth + 1)
            walk(item, depth + 1)


def quote(text):
    out = ['"']
    for character in text:
        if character == '"':
            out.append('\\"')
        elif character == "\\":
            out.append("\\\\")
        elif ord(character) < 0x20:
            out.append("\\u%04x" % ord(character))
        else:
            out.append(character)
    out.append('"')
    return "".join(out)


def emit(value):
    if value is None:
        return "null"
    if value is True:
        return "true"
    if value is False:
        return "false"
    if isinstance(value, Loose):
        raise Refused
    if isinstance(value, int):
        return str(value)
    if isinstance(value, str):
        return quote(value)
    if isinstance(value, list):
        return "[" + ",".join(emit(item) for item in value) + "]"
    if isinstance(value, dict):
        keys = sorted(value, key=lambda key: key.encode("utf-8"))
        return "{" + ",".join(quote(key) + ":" + emit(value[key]) for key in keys) + "}"
    raise Refused


def canonical(text):
    try:
        root = json.loads(text, object_pairs_hook=pairs, parse_int=integer, parse_float=Loose, parse_constant=refuse)
    except (ValueError, RecursionError, Refused):
        return None
    try:
        walk(root)
    except Refused:
        return None
    return project(root)


def project(root):
    try:
        entries = root["implementation"]["entries"]
        parts = [("contract", root["contract"]), ("entries", entries), ("runtimes", root["runtimes"]), ("selected", root["selected"])]
        return "{" + ",".join(quote(key) + ":" + emit(value) for key, value in parts) + "}"
    except (KeyError, TypeError, Refused):
        return None


BASE = {
    "contract": 1,
    "selected": "bun",
    "runtimes": {"bun": {"version": "1.4.2", "distributions": [{"sha256": "a" * 64, "bytes": 123}]}},
    "implementation": {
        "version": {"file": "package.json", "key": "version"},
        "entries": {"build": {"script": "door.ts", "prefix": ["repo"]}, "workspace": {"script": "script.ts", "prefix": []}},
    },
    "messages": {"ready": {"en": "Ready", "de": "Bereit"}},
    "languages": ["en", "de"],
}


def variant(change):
    value = json.loads(json.dumps(BASE))
    change(value)
    return json.dumps(value, ensure_ascii=False)


def cases():
    base = json.dumps(BASE, ensure_ascii=False)
    shuffled = json.dumps(dict(reversed(list(BASE.items()))), ensure_ascii=False)
    spaced = json.dumps(BASE, ensure_ascii=False, indent=4)
    runtime = lambda value: value["runtimes"]["bun"]["distributions"][0].update(sha256="b" * 64)
    entry = lambda value: value["implementation"]["entries"]["build"].update(script="other.ts")
    texts = lambda value: (value["messages"]["ready"].update(en="Ready now"), value.update(languages=["de", "en", "fr"]), value.update(restart={"policy": "x"}))
    rows = [
        ("base", base),
        ("keys in another order", shuffled),
        ("indented", spaced),
        ("surrounding blanks", " \n" + base + "\n "),
        ("texts languages and restart are not authority", variant(texts)),
        ("runtime archive pin changes", variant(runtime)),
        ("implementation entry changes", variant(entry)),
        ("contract changes", variant(lambda value: value.update(contract=2))),
        ("selected runtime changes", variant(lambda value: value.update(selected="node"))),
        ("implementation missing", variant(lambda value: value.pop("implementation"))),
        ("entries missing", variant(lambda value: value["implementation"].pop("entries"))),
        ("runtimes missing", variant(lambda value: value.pop("runtimes"))),
        ("root is a list", "[]"),
        ("duplicate key", base.replace('"contract": 1', '"contract": 1, "contract": 2', 1)),
        ("duplicate key in a text", base.replace('"en": "Ready"', '"en": "Ready", "en": "Ok"', 1)),
        ("fraction in authority", variant(lambda value: value["runtimes"]["bun"].update(maximum=1.5))),
        ("exponent in authority", base.replace('"bytes": 123', '"bytes": 1e2', 1)),
        ("negative zero in authority", base.replace('"bytes": 123', '"bytes": -0', 1)),
        ("leading zero", base.replace('"bytes": 123', '"bytes": 0123', 1)),
        ("fraction outside authority is only skipped", variant(lambda value: value["messages"].update(ratio=0.5))),
        ("trailing comma", base[:-1] + ",}"),
        ("trailing garbage", base + " x"),
        ("empty", ""),
        ("byte order mark", "﻿" + base),
        ("escaped characters", variant(lambda value: value["runtimes"]["bun"].update(note="café 😀 \\ \" / \u0001"))),
        ("escapes written out", base.replace('"version": "1.4.2"', '"version": "\\u0031\\u002e4.2\\/"', 1)),
        ("lone high surrogate", base.replace('"version": "1.4.2"', '"version": "\\ud800"', 1)),
        ("lone low surrogate", base.replace('"version": "1.4.2"', '"version": "\\udc00"', 1)),
        ("raw control character in a string", base.replace('"version": "1.4.2"', '"version": "1\u00014"', 1)),
        ("unknown escape", base.replace('"version": "1.4.2"', '"version": "\\q"', 1)),
        ("sorted by utf-8 bytes", variant(lambda value: value["runtimes"].update({"é": 1, "z": 2, "B": 3}))),
        ("nesting within the bound", variant(lambda value: value["runtimes"].update(deep=json.loads("[" * 20 + "]" * 20)))),
        ("nesting beyond the bound", variant(lambda value: value["runtimes"].update(deep=json.loads("[" * 60 + "]" * 60)))),
        ("nesting beyond the bound outside authority", variant(lambda value: value["messages"].update(deep=json.loads("[" * 60 + "]" * 60)))),
    ]
    return [{"name": name, "registry": text, "canonical": canonical(text)} for name, text in rows]


def main():
    fixture = HERE / "🔣️.json"
    expected = json.dumps(cases(), ensure_ascii=False, indent=2) + "\n"
    try:
        fixtures.expect_fixture(fixture, expected)
    except fixtures.FixtureMismatch as mismatch:
        print(mismatch, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
