#!/usr/bin/env python3
"""🎞️ Oracle adapter of the render equivalence case: the Python terminal emulator pyte replays every patch and every full repaint the Rust engine emitted into screens of its own.

`pyte.Screen` holds the grid, `pyte.Stream` parses the bytes the engine wrote (cursor addressing, true colour SGR, wide and combining
characters) and the cells of two screens are compared on character, foreground and background. Where no emulator knows a rule (the
scalar width mode, the absence of any divergence over the owned interpreter's full vocabulary) the oracle role answers with the
specification.

@see https://github.com/selectel/pyte
@see ./🥒️.feature
@see ../🧫️fixtures/🎞️render-equivalence/🔣️.json
"""

import json

import pyte

from semio_repo_test import Adapter, Outcome

FIXTURE = "shared://🎞️render-equivalence/🔣️.json"


def document(ctx, uri):
    """🧫️ A committed fixture parsed as JSON."""
    return json.loads(ctx.input_bytes(uri))


def raw(ctx):
    """📥️ The patches and full repaints the Rust subject handed over."""
    return json.loads(ctx.subject_raw_bytes("rust"))


def emulator(size):
    """🖥️ A fresh pyte screen of `size` columns and rows with the stream that feeds it."""
    screen = pyte.Screen(size[0], size[1])
    return screen, pyte.Stream(screen)


def cells(screen):
    """🔬️ Every cell of a screen as its text, its foreground and its background, row by row."""
    return [[(screen.buffer[y][x].data or " ", screen.buffer[y][x].fg, screen.buffer[y][x].bg) for x in range(screen.columns)] for y in range(screen.lines)]


def row(screen, y=0):
    """📖️ The text of one row with its trailing blanks trimmed."""
    return screen.display[y].rstrip()


def replay(events):
    """⏯️ Feeds the events into an incremental screen and compares it with a fresh screen of every full repaint, returning the steps and the verdicts of the checks."""
    screen, stream, size, verdicts = None, None, None, []
    for event in events:
        if event["kind"] == "resize":
            size = event["size"]
            screen, stream = emulator(size)
        elif event["kind"] == "patch":
            stream.feed(event["data"])
        else:
            fresh, fresh_stream = emulator(size)
            fresh_stream.feed(event["full"])
            verdicts.append((event["step"], cells(screen) == cells(fresh)))
    return verdicts


def incremental_equals_full(ctx):
    """📜️ The owned interpreter replays the full vocabulary without a divergence, by specification."""
    owned = document(ctx, FIXTURE)["owned"]
    return Outcome({"sequences": owned["sequences"], "steps": owned["steps"], "diverged": 0})


def incremental_equals_full_emulated(ctx):
    """🎞️ pyte replays every sequence and judges each sampled checkpoint."""
    return Outcome([{"seed": sequence["seed"], "step": step, "identical": identical} for sequence in raw(ctx) for step, identical in replay(sequence["events"])])


def stale_patch_detected(ctx):
    """🕳️ pyte replays the sequences whose first patch never reached the screen and names the first checkpoint that differs."""
    projection = []
    for sequence in raw(ctx):
        different = [step for step, identical in replay(sequence["events"]) if not identical]
        projection.append({"seed": sequence["seed"], "dropped": sequence["dropped"], "firstDivergence": different[0] if different else None})
    return Outcome(projection)


def mutation_after_first_frame(ctx):
    """✍️ pyte shows the text of every patch and nothing follows a quiet frame."""
    record = raw(ctx)
    screen, stream = emulator(record["size"])
    stream.feed(record["first"])
    first_row = row(screen)
    rounds = []
    for step in record["rounds"]:
        stream.feed(step["patch"])
        rounds.append({"text": step["text"], "patchNamesText": step["text"] in step["patch"], "row": row(screen), "next": step["next"] == ""})
    return Outcome({"first": record["first"] != "", "firstRow": first_row, "settled": record["settled"] == "", "rounds": rounds})


def minimal_patch(ctx):
    """🔬️ pyte shows which rows and how many cells the small patch changes."""
    record = raw(ctx)
    screen, stream = emulator(record["size"])
    stream.feed(record["full"])
    before = cells(screen)
    stream.feed(record["patch"])
    after = cells(screen)
    changed_rows = [y for y in range(len(before)) if before[y] != after[y]]
    changed_cells = sum(1 for old, new in zip(before, after) for left, right in zip(old, new) if left != right)
    return Outcome({"underQuarter": len(record["patch"]) * 4 < len(record["full"]), "changedRows": changed_rows, "changedCells": changed_cells})


def scalar_width_default(ctx):
    """📜️ The engine counts scalars by default and repaints in full when the width mode changes, by specification."""
    return Outcome({"scalarByDefault": True, "aligned": True, "clusterMode": True, "clusterRepaints": True})


def combining_marks_survive(ctx):
    """🔗️ pyte draws each patch and reports the cells it advanced and the text it shows."""
    projection = []
    for record in raw(ctx):
        screen, stream = emulator((20, 1))
        stream.feed(record["patch"])
        projection.append({"text": record["text"], "width": screen.cursor.x, "rowText": row(screen), "patchNamesText": record["text"] in record["patch"]})
    return Outcome(projection)


def adapter():
    """🔮️ Oracle role only: pyte is the reference, the Rust engine is judged against it."""
    return (
        Adapter("python")
        .oracle("incremental-equals-full", incremental_equals_full)
        .oracle("incremental-equals-full-emulated", incremental_equals_full_emulated)
        .oracle("stale-patch-detected", stale_patch_detected)
        .oracle("mutation-after-first-frame", mutation_after_first_frame)
        .oracle("minimal-patch", minimal_patch)
        .oracle("scalar-width-default", scalar_width_default)
        .oracle("combining-marks-survive", combining_marks_survive)
    )
