#!/usr/bin/env python3
"""🌐️ Oracle of the dashboard labels case, in Python: the standard library reads the catalogue straight from the Rust source of the labels crate.

``string.Formatter`` parses the placeholders of every text and fills them, ``re`` and ``ast.literal_eval`` read the
catalogue rows and the action table out of the source, ``json`` reads the shipped keymap, and ``unicodedata`` measures
the cells a fitted caption may take. The subject is the compiled catalogue of the labels crate; neither sees the other.

@see https://docs.python.org/3/library/string.html#string.Formatter
@see https://docs.python.org/3/library/unicodedata.html
@see ./🥒️.feature
@see ../../🖥️terminal/🌐️labels/🦀️.rs
"""

import ast
import json
import os
import re
import string
import unicodedata

from semio_repo_test import Adapter, Outcome

OWNER = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
CATALOGUE = f"{OWNER}/🖥️terminal/🌐️labels/🦀️.rs"
KEYMAP = f"{OWNER}/⚙️preferences/⌨️keymap/🔣️.json"
VIEW_SOURCES = ["⌨️controls", "📡️sessions", "📋️panes", "🪟️windows"]
ROW = re.compile(r'^\s*(\w+):\s*("(?:[^"\\]|\\.)*")\s*,\s*("(?:[^"\\]|\\.)*")\s*;\s*$')
ACTION = re.compile(r'"([a-z][a-z-]*)"\s*=>\s*self\.(\w+)')


def read(ctx, relative):
    """📖️ A text file of the repository."""
    with open(os.path.join(ctx.repo_root, relative), encoding="utf-8") as handle:
        return handle.read()


def catalogue(ctx):
    """📚️ The rows of the label macro: name, English text and German text, in source order."""
    source = read(ctx, CATALOGUE)
    start = source.index("dashboard_labels! {")
    rows = []
    for line in source[start:source.index("\n}\n", start)].split("\n")[1:]:
        found = ROW.match(line)
        if found:
            rows.append((found.group(1), ast.literal_eval(found.group(2)), ast.literal_eval(found.group(3))))
    return rows


def placeholders(label):
    """🧩️ The placeholder names of a text, sorted."""
    return sorted(name for _, name, _, _ in string.Formatter().parse(label) if name)


def fill(label, **values):
    """🖊️ A text with its placeholders filled."""
    return string.Formatter().vformat(label, (), values)


def cells(text):
    """📏️ The cells a text takes: wide and fullwidth characters take two, combining ones none."""
    return sum(0 if unicodedata.combining(char) else 2 if unicodedata.east_asian_width(char) in "WF" else 1 for char in text)


def labels_complete(ctx):
    """✅️ Every label is complete in both languages with the same placeholders."""
    rows = catalogue(ctx)
    translated = sum(1 for _, en, de in rows if en != de)
    return Outcome({
        "count": len(rows),
        "sameCount": True,
        "mostlyTranslated": translated * 10 > len(rows) * 9,
        "labels": {name: {"complete": bool(en) and bool(de), "aligned": placeholders(en) == placeholders(de), "placeholders": placeholders(en)} for name, en, de in rows},
    })


def actions_have_text(ctx):
    """🕹️ Every action id of the shipped keymap names a catalogue field with a text in both languages."""
    fields = {name: (en, de) for name, en, de in catalogue(ctx)}
    table = dict(ACTION.findall(read(ctx, CATALOGUE)))
    keymap = json.loads(read(ctx, KEYMAP))
    actions = sorted({binding["action"] for binding in keymap["bindings"]} | {"send-prefix"})
    return Outcome({action: {"en": bool(fields.get(table.get(action), ("", ""))[0]), "de": bool(fields.get(table.get(action), ("", ""))[1])} for action in actions})


def catalogue_follows_language(ctx):
    """🗣️ The title of the tasks and a filled exit code in each language."""
    fields = {name: (en, de) for name, en, de in catalogue(ctx)}
    return Outcome({language: {"titleTasks": fields["title_tasks"][column], "exitCode": fill(fields["exit_code"][column], code="3")} for column, language in enumerate(["en", "de"])})


def no_hard_coded_text(ctx):
    """🔍️ The English catalogue texts that a source of the view spells out itself as a quoted literal."""
    candidates = [en for _, en, _ in catalogue(ctx) if len(en) >= 10 and " " in en and not any(char in en for char in '{\\"')]
    projection = {}
    for folder in VIEW_SOURCES:
        source = read(ctx, f"{OWNER}/🖥️terminal/{folder}/🦀️.rs")
        projection[folder] = sorted({label for label in candidates if f'"{label}"' in source})
    if any(projection.values()):
        raise AssertionError(f"catalogue texts are spelled out in the sources of the view: {projection}")
    return Outcome(projection)


def command_line_follows_preference(ctx):
    """💬️ The daemon command messages of each language the explicit flag chooses."""
    fields = {name: (en, de) for name, en, de in catalogue(ctx)}
    return Outcome({language: {
        "usage": fields["cli_daemon_usage"][column],
        "stopped": fields["cli_daemon_stopped"][column],
        "unknownVerb": fill(fields["cli_unknown_verb"][column], verb="x"),
        "status": fill(fields["cli_daemon_status"][column], pid="7", build="b", count="2", endpoint="e"),
    } for column, language in enumerate(["en", "de"])})


def caption_keeps_state(ctx):
    """🏷️ What a fitted caption must keep: the head of the path, an ellipsis, the state and the position, within the width."""
    fields = {name: (en, de) for name, en, de in catalogue(ctx)}
    path = "/".join(["a" * 30, "b" * 30, "c" * 30, "d" * 30]) + "/ende.txt"
    projection = {}
    for column, (language, position) in enumerate([("en", "line 1 · column 1"), ("de", "Zeile 1 · Spalte 1")]):
        tail = f" · {fields['source_saved'][column]} · {position}"
        full = f"{path}{tail}"
        projection[language] = {
            "full": full,
            "unlimited": full,
            "widths": {str(width): {"fitted": cells("a…" + tail) <= width < cells(full)} for width in (40, 60, 100)},
        }
    return Outcome(projection)


def adapter():
    """🔮️ Oracle role only: the Python standard library is the reference, the compiled catalogue is judged against it."""
    return (
        Adapter("python")
        .oracle("labels-complete", labels_complete)
        .oracle("actions-have-text", actions_have_text)
        .oracle("catalogue-follows-language", catalogue_follows_language)
        .oracle("no-hard-coded-text", no_hard_coded_text)
        .oracle("command-line-follows-preference", command_line_follows_preference)
        .oracle("caption-keeps-state", caption_keeps_state)
    )
