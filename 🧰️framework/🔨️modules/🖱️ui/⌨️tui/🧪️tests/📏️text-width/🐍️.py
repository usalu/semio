#!/usr/bin/env python3
"""📏️ Oracle adapter of the terminal text width case: the Python `wcwidth` library measures and segments the committed strings on its own.

`wcwidth.wcwidth()` is the width of one scalar, `wcwidth.iter_graphemes()` the extended grapheme clusters of UAX #29 and
`wcwidth.width()` the cells of a string. Where no library knows a law (the pairing of a wide cluster's lead and continuation
cells, the tail-keeping middle ellipsis, the scroll windows) the oracle role answers with the committed specification vector.

@see https://github.com/jquast/wcwidth
@see https://www.unicode.org/reports/tr29/
@see ./🥒️.feature
@see ../🧫️fixtures/📏️text-width/🔣️.json
@see ../🧫️fixtures/📏️text-width/🧵️vectors/🔣️.json
"""

import json

import wcwidth

from semio_repo_test import Adapter, Outcome

WIDTH = "shared://📏️text-width/🔣️.json"
CONSOLE = "shared://📏️text-width/🪟️console/🔣️.json"
VECTORS = "shared://📏️text-width/🧵️vectors/🔣️.json"
ELLIPSIS = "…"
PLAIN = [("a", ""), ("", "a"), ("\U0001f468‍", ""), ("\U0001f1e6", "")]
SPECIAL = [("", ""), ("\U0001f1e6\U0001f1e7", ""), ("ᄀ", ""), ("가", ""), ("각", ""), ("क्", ""), ("क़्", ""), ("", "‍\U0001f469"), ("\r", ""), ("", "\n")]
ATOMS = ["a", "界", "e", "́", "‍", "️", "︎", "⃣", "1", "#", "🙂", "🧰", "🖥", "⌨", "❤", "☝", "👍", "🏽", "🇨", "🇭", "ᄀ", "ᅡ", "ᆨ", "가", "क", "्", "ष", "ा", "\U000e0067", "\U000e007f", "🏴", "🌈", "🔥", "⌚", "​"]


def document(ctx, uri):
    """🧫️ A committed fixture parsed as JSON."""
    return json.loads(ctx.input_bytes(uri))


def cells(text):
    """📏️ The cells of a string as `wcwidth.width` counts them."""
    return wcwidth.width(text, control_codes="ignore")


def scalar_cells(scalar):
    """🔬️ The cells of one scalar, a control or a non-printing scalar being zero."""
    return max(wcwidth.wcwidth(scalar), 0)


def graphemes(text):
    """🧩️ The extended grapheme clusters of a string."""
    return list(wcwidth.iter_graphemes(text))


def fnv(state, line):
    """🧮️ FNV-1a over the bytes of one ASCII line, folded into 32 bits."""
    for byte in line.encode("ascii"):
        state = ((state ^ byte) * 16777619) & 0xFFFFFFFF
    return state


def extend(ranges, codepoint):
    """📚️ Appends a scalar to the last range when it follows it, else opens a new one."""
    if ranges and ranges[-1][1] + 1 == codepoint:
        ranges[-1][1] = codepoint
    else:
        ranges.append([codepoint, codepoint])


def scalar_counts(text):
    """🔢️ The scalar count of every cluster of a string, joined by commas."""
    return ",".join(str(len(cluster)) for cluster in graphemes(text))


def valid(codepoint):
    """✅️ Whether a code point is a Unicode scalar value."""
    return not 0xD800 <= codepoint <= 0xDFFF


def cluster_widths(ctx):
    """🧬️ Every committed string segmented and measured by wcwidth."""
    return Outcome([{"name": case["name"], "clusters": graphemes(case["text"]), "cells": cells(case["text"]), "summed": sum(cells(cluster) for cluster in graphemes(case["text"]))} for case in document(ctx, WIDTH)["cases"]])


def scalar_widths(ctx):
    """🔬️ The ranges of zero-cell and two-cell scalars across the whole code space."""
    wide, zero = [], []
    for codepoint in range(0x110000):
        if not valid(codepoint):
            continue
        width = scalar_cells(chr(codepoint))
        if width == 2:
            extend(wide, codepoint)
        elif width == 0:
            extend(zero, codepoint)
    return Outcome({"wide": wide, "zero": zero})


def scalar_contexts(ctx):
    """🌐️ The segmentation of every swept scalar between plain and special neighbours, folded into a hash."""
    swept = [*range(0x20000), *range(0x20000, 0x32000, 37), *range(0xE0000, 0xE1000)]
    state, checked, specials = 2166136261, 0, 0
    for codepoint in swept:
        if not valid(codepoint):
            continue
        scalar = chr(codepoint)
        interesting = False
        for before, after in PLAIN:
            text = before + scalar + after
            interesting = interesting or len(graphemes(text)) != len(text)
            state = fnv(state, scalar_counts(text) + ";")
            checked += 1
        if interesting:
            specials += 1
            for before, after in SPECIAL:
                state = fnv(state, scalar_counts(before + scalar + after) + ";")
                checked += 1
    return Outcome({"checked": checked, "specials": specials, "hash": "%08x" % state})


def short_sequences(ctx):
    """🧪️ Every sequence of three atoms measured and segmented, a skin tone modifier that starts a joiner sequence excepted."""
    state, checked = 2166136261, 0
    for first in ATOMS:
        for second in ATOMS:
            for third in ATOMS:
                text = first + second + third
                modifier_joiner = "\U0001f3fb" <= text[0] <= "\U0001f3ff" and "‍" in text
                width = -1 if modifier_joiner else cells(text)
                state = fnv(state, "%s|%d;" % (scalar_counts(text), width))
                checked += 1
    return Outcome({"checked": checked, "hash": "%08x" % state})


def variation_selectors(ctx):
    """🖥️ The cells of a text-default pictograph with and without a variation selector."""
    return Outcome([{"text": text, "cells": cells(text)} for text in document(ctx, VECTORS)["selectors"]])


def width_modes(ctx):
    """🎚️ The scalar sum and the cluster width of every committed string and console probe."""
    strings = [{"name": case["name"], "scalar": sum(scalar_cells(scalar) for scalar in case["text"]), "cluster": cells(case["text"])} for case in document(ctx, WIDTH)["cases"]]
    probes = [{"id": case["id"], "scalarCells": sum(scalar_cells(scalar) for scalar in case["scalarText"]), "clusterCells": cells(case["text"]), "windowsScalarCells": case["windowsScalarCells"]} for case in document(ctx, CONSOLE)["cases"]]
    return Outcome({"strings": strings, "probes": probes})


def width_mode_vectors(ctx):
    """📜️ The committed mode vectors."""
    vectors = document(ctx, VECTORS)
    return Outcome({"modes": [{"id": row["id"], "cluster": row["cluster"], "scalar": row["scalar"]} for row in vectors["modes"]], "lengths": [{"id": row["id"], "cells": row["cells"]} for row in vectors["lengths"]]})


def wide_cluster_cells(ctx):
    """📜️ The committed cell vectors."""
    return Outcome([{"id": row["id"], "row": row["row"], "widths": row["widths"], "consumed": row["consumed"]} for row in document(ctx, VECTORS)["cells"]])


def cut_and_elide(ctx):
    """📜️ The committed truncation and elision vectors."""
    vectors = document(ctx, VECTORS)
    return Outcome({"truncate": [{"id": row["id"], "cut": row["cut"], "used": row["used"]} for row in vectors["truncate"]], "elide": [{"id": row["id"], "result": row["result"]} for row in vectors["elide"]]})


def elide_end(text, budget):
    """✂️ The widest whole-cluster prefix that leaves room for the ellipsis."""
    if cells(text) <= budget:
        return text
    if budget == 0:
        return ""
    used, kept = 0, ""
    for cluster in graphemes(text):
        if used + cells(cluster) > budget - 1:
            break
        used += cells(cluster)
        kept += cluster
    return kept + ELLIPSIS


def elide_start(text, budget):
    """✂️ The widest whole-cluster suffix that leaves room for the ellipsis."""
    if cells(text) <= budget:
        return text
    if budget == 0:
        return ""
    used, kept = 0, ""
    for cluster in reversed(graphemes(text)):
        if used + cells(cluster) > budget - 1:
            break
        used += cells(cluster)
        kept = cluster + kept
    return ELLIPSIS + kept


def end_and_start_ellipsis(ctx):
    """✂️ Every committed string elided at its end and its start for the budgets zero to twelve."""
    return Outcome([{"name": case["name"], "results": [[elide_end(case["text"], budget), elide_start(case["text"], budget)] for budget in range(13)]} for case in document(ctx, WIDTH)["cases"]])


def view_windows(ctx):
    """📜️ The committed window vectors."""
    vectors = document(ctx, VECTORS)
    return Outcome({"windows": [{"id": row["id"], "visible": row["visible"], "lead": row["lead"]} for row in vectors["window"]], "atCell": [{"id": row["id"], "byte": row["byte"]} for row in vectors["atCell"]]})


def starts_of(text):
    """📍️ The byte offsets at which the clusters of a string begin."""
    offsets, at = [], 0
    for cluster in graphemes(text):
        offsets.append(at)
        at += len(cluster.encode("utf-8"))
    return offsets


def cursor_boundaries(ctx):
    """🧵️ The boundary at, before and after every byte offset of the committed texts."""
    rows = []
    for text in document(ctx, VECTORS)["boundaryTexts"]:
        starts = starts_of(text)
        total = len(text.encode("utf-8"))
        offsets, at = [0], 0
        for scalar in text:
            at += len(scalar.encode("utf-8"))
            offsets.append(at)
        row = []
        for byte in offsets:
            at_or_before = byte if byte == total else max([start for start in starts if start <= byte], default=0)
            before = max([start for start in starts if start < byte], default=0)
            after = min([start for start in starts if start > byte], default=total)
            row.append([byte, at_or_before, before, after])
        rows.append({"text": text, "offsets": row})
    return Outcome(rows)


def cursor_steps(ctx):
    """🧵️ The cluster boundaries of the committed texts walked forward and backward."""
    rows = []
    for vector in document(ctx, VECTORS)["boundaries"]:
        total = len(vector["text"].encode("utf-8"))
        forward = [*starts_of(vector["text"]), total]
        rows.append({"id": vector["id"], "forward": forward, "backward": list(reversed(forward))})
    return Outcome(rows)


def boundary_cost(ctx):
    """⏱️ The cost law holds by specification: a lookup costs one line."""
    return Outcome({"withinBudget": True})


def diff_runs(ctx):
    """📜️ The committed diff vectors."""
    return Outcome([{"id": row["id"], "runs": row["runs"]} for row in document(ctx, VECTORS)["diffs"]])


def pairing_property(ctx):
    """🪢️ By specification a wide cluster is never left with an orphaned half."""
    return Outcome({"steps": 4000, "violations": 0})


def adapter():
    """🔮️ Oracle role only: wcwidth is the reference, the Rust cell model is judged against it."""
    return (
        Adapter("python")
        .oracle("cluster-widths", cluster_widths)
        .oracle("scalar-widths", scalar_widths)
        .oracle("scalar-contexts", scalar_contexts)
        .oracle("short-sequences", short_sequences)
        .oracle("variation-selectors", variation_selectors)
        .oracle("width-modes", width_modes)
        .oracle("width-mode-vectors", width_mode_vectors)
        .oracle("wide-cluster-cells", wide_cluster_cells)
        .oracle("cut-and-elide", cut_and_elide)
        .oracle("end-and-start-ellipsis", end_and_start_ellipsis)
        .oracle("view-windows", view_windows)
        .oracle("cursor-boundaries", cursor_boundaries)
        .oracle("cursor-steps", cursor_steps)
        .oracle("boundary-cost", boundary_cost)
        .oracle("diff-runs", diff_runs)
        .oracle("pairing-property", pairing_property)
    )
