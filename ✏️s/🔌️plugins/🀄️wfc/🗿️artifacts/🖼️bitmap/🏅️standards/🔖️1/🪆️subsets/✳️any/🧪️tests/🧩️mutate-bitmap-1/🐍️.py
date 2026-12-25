"""🐍️ s.wfc.bitmap — an INDEPENDENT second implementation of the document and all fourteen typed
mutations, written from `../../🧬️schema/📸️snapshot/🔣️.json`, the fourteen per-kind payload schemas, and
RFC 4648 §4 for the pixel carrier. It imports nothing from this repository and transliterates none
of its Rust: the base64 codec below is written from the RFC, not ported.

Run it standalone from the repository root:

    python3 "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧩️mutate-bitmap-1/🐍️.py"

It replays every committed quintet: applies the mutation to `before`, requires the committed `after`
member by member, computes its OWN inverse and requires `before` back, and checks that the committed
diff declares exactly the lanes that moved.
"""

import base64
import json
import math
import os
import sys

ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
VALUE = {character: index for index, character in enumerate(ALPHABET)}

HERE = os.path.dirname(os.path.abspath(__file__))
SUBSET = os.path.abspath(os.path.join(HERE, "..", ".."))
FIXTURES = os.path.join(SUBSET, "🧪️tests", "🧫️fixtures", "🧬️mutations")


def decode_base64(text):
    """🔤️ RFC 4648 §4 standard base64 with padding — written from the RFC."""
    if len(text) % 4:
        raise ValueError("base64 length is not a multiple of four")
    out = bytearray()
    for start in range(0, len(text), 4):
        quad = text[start : start + 4]
        pad = quad.count("=")
        if pad > 2 or (pad and not quad.endswith("=" * pad)):
            raise ValueError("misplaced base64 padding")
        triple = 0
        for offset, character in enumerate(quad):
            triple |= (0 if character == "=" else VALUE[character]) << (18 - 6 * offset)
        out.append((triple >> 16) & 0xFF)
        if pad < 2:
            out.append((triple >> 8) & 0xFF)
        if pad < 1:
            out.append(triple & 0xFF)
    return bytes(out)


def encode_base64(data):
    out = []
    for start in range(0, len(data), 3):
        chunk = data[start : start + 3]
        triple = (chunk[0] << 16) | ((chunk[1] if len(chunk) > 1 else 0) << 8) | (chunk[2] if len(chunk) > 2 else 0)
        out.append(ALPHABET[(triple >> 18) & 63])
        out.append(ALPHABET[(triple >> 12) & 63])
        out.append(ALPHABET[(triple >> 6) & 63] if len(chunk) > 1 else "=")
        out.append(ALPHABET[triple & 63] if len(chunk) > 2 else "=")
    return "".join(out)


def indices(document):
    buffer = decode_base64(document["input"]["pixels"])
    if len(buffer) != document["input"]["width"] * document["input"]["height"]:
        raise ValueError("the pixel buffer is not width * height bytes")
    return bytearray(buffer)


def with_indices(document, buffer):
    document["input"]["pixels"] = encode_base64(bytes(buffer))
    return document


def pin_order(pin):
    return (pin["y"], pin["x"])


def apply_mutation(document, mutation):
    """🧬️ The whole vocabulary. Raises `Fatal` for every refusal the specification declares."""
    document = json.loads(json.dumps(document))
    (kind, payload), = mutation.items()
    if kind == "ChangeSeed":
        if document["seed"] == payload["seed"]:
            return document, ["mutation.no-op"]
        document["seed"] = payload["seed"]
        return document, []
    if kind == "ChangeSolver":
        solver = payload["solver"]
        if solver_refusal(solver):
            raise Fatal("mutation.invariant")
        if document["solver"] == solver:
            return document, ["mutation.no-op"]
        document["solver"] = json.loads(json.dumps(solver))
        return document, []
    if kind == "ResizeInput":
        width, height = payload["width"], payload["height"]
        if width == 0 or height == 0 or width > 512 or height > 512:
            raise Fatal("mutation.invariant")
        if (width, height) == (document["input"]["width"], document["input"]["height"]):
            return document, ["mutation.no-op"]
        old = indices(document)
        grown = bytearray(width * height)
        for y in range(min(height, document["input"]["height"])):
            for x in range(min(width, document["input"]["width"])):
                grown[y * width + x] = old[y * document["input"]["width"] + x]
        document["input"]["width"], document["input"]["height"] = width, height
        return with_indices(document, grown), []
    if kind == "SetInputPixels":
        region = decode_base64(payload["pixels"])
        width, height = payload["width"], payload["height"]
        if width == 0 or height == 0 or len(region) != width * height:
            raise Fatal("mutation.invariant")
        if payload["x"] + width > document["input"]["width"] or payload["y"] + height > document["input"]["height"]:
            raise Fatal("mutation.invariant")
        if any(index >= len(document["input"]["palette"]) for index in region):
            raise Fatal("mutation.target-missing")
        buffer = indices(document)
        prior = bytearray()
        for row in range(height):
            start = (payload["y"] + row) * document["input"]["width"] + payload["x"]
            prior += buffer[start : start + width]
        if bytes(prior) == region:
            return document, ["mutation.no-op"]
        for row in range(height):
            start = (payload["y"] + row) * document["input"]["width"] + payload["x"]
            buffer[start : start + width] = region[row * width : (row + 1) * width]
        return with_indices(document, buffer), []
    if kind == "AddPaletteColor":
        index = payload["index"]
        palette = document["input"]["palette"]
        if index > len(palette) or len(palette) >= 256 or any(not 0 <= value <= 255 for value in payload["color"].values()):
            raise Fatal("mutation.invariant")
        palette.insert(index, payload["color"])
        buffer = indices(document)
        for position, value in enumerate(buffer):
            if value >= index:
                buffer[position] = value + 1
        for pin in document.get("pinned", []):
            if pin["color"] >= index:
                pin["color"] += 1
        return with_indices(document, buffer), []
    if kind == "ChangePaletteColor":
        index = payload["index"]
        palette = document["input"]["palette"]
        if index >= len(palette):
            raise Fatal("mutation.target-missing")
        if any(not 0 <= value <= 255 for value in payload["color"].values()):
            raise Fatal("mutation.invariant")
        if palette[index] == payload["color"]:
            return document, ["mutation.no-op"]
        palette[index] = payload["color"]
        return document, []
    if kind == "RemovePaletteColor":
        index = payload["index"]
        palette = document["input"]["palette"]
        if index >= len(palette):
            raise Fatal("mutation.target-missing")
        if len(palette) == 1:
            raise Fatal("mutation.invariant")
        buffer = indices(document)
        used = set(buffer) | {pin["color"] for pin in document.get("pinned", [])} | {row["color"] for row in document.get("restricted", [])}
        if index in used:
            raise Fatal("mutation.target-referenced")
        palette.pop(index)
        for position, value in enumerate(buffer):
            if value > index:
                buffer[position] = value - 1
        for row in document.get("pinned", []) + document.get("restricted", []):
            if row["color"] > index:
                row["color"] -= 1
        return with_indices(document, buffer), []
    if kind == "ResizeOutput":
        width, height = payload["width"], payload["height"]
        if width == 0 or height == 0 or width > 512 or height > 512:
            raise Fatal("mutation.invariant")
        output = {"width": width, "height": height, "periodic": payload["periodic"]}
        if document["output"] == output:
            return document, ["mutation.no-op"]
        kept = [pin for pin in document.get("pinned", []) if pin["x"] < width and pin["y"] < height]
        narrowed = [row for row in document.get("restricted", []) if row["x"] < width and row["y"] < height]
        cascaded = len(document.get("pinned", [])) - len(kept) + len(document.get("restricted", [])) - len(narrowed)
        document["restricted"] = narrowed
        document["output"] = output
        document["pinned"] = kept
        return document, (["mutation.cascade"] if cascaded else [])
    if kind == "ChangeModel":
        if not 2 <= payload["patternSize"] <= 5 or not 1 <= payload["symmetry"] <= 8:
            raise Fatal("mutation.invariant")
        ground = payload.get("ground")
        if ground is not None and ground >= len(document["input"]["palette"]):
            raise Fatal("mutation.target-missing")
        model = {"patternSize": payload["patternSize"], "symmetry": payload["symmetry"], "periodicInput": payload["periodicInput"]}
        if ground is not None:
            model["ground"] = ground
        if document["model"] == model:
            return document, ["mutation.no-op"]
        document["model"] = model
        return document, []
    if kind == "PinPixel":
        x, y, color = payload["x"], payload["y"], payload["color"]
        if not takes_pin(document, x, y, min(color, UNPIN - 1)):
            return document, ["mutation.partial"]
        pins = document.setdefault("pinned", [])
        for pin in pins:
            if (pin["x"], pin["y"]) == (x, y):
                if pin["color"] == color:
                    return document, ["mutation.no-op"]
                pin["color"] = color
                return document, []
        pins.append({"x": x, "y": y, "color": color})
        pins.sort(key=pin_order)
        return document, []

    if kind == "UnpinPixel":
        pins = document.setdefault("pinned", [])
        remaining = [pin for pin in pins if (pin["x"], pin["y"]) != (payload["x"], payload["y"])]
        if len(remaining) == len(pins):
            return document, ["mutation.partial"]
        document["pinned"] = remaining
        return document, []
    if kind == "PaintInputStroke":
        points = [(point["x"], point["y"]) for point in payload["points"]]
        if not 1 <= len(points) <= 4096:
            raise Fatal("mutation.invariant")
        if payload["color"] >= len(document["input"]["palette"]):
            raise Fatal("mutation.target-missing")
        walked = stroke_cells(points)
        extent = stroke_extent(document, points)
        if extent is None:
            raise Fatal("mutation.target-missing")
        (x, y, width, height), inside = extent
        buffer = indices(document)
        changed = False
        for cell_x, cell_y in inside:
            position = cell_y * document["input"]["width"] + cell_x
            changed = changed or buffer[position] != payload["color"]
            buffer[position] = payload["color"]
        if not changed:
            return document, ["mutation.no-op"]
        return with_indices(document, buffer), (["mutation.partial"] if len(inside) < len(walked) else [])
    if kind == "PinSolution":
        pins = payload["pins"]
        if not isinstance(pins, list) or not 0 < len(pins) <= 512 * 512:
            raise Fatal("mutation.invariant")
        if any(set(pin) != {"x", "y", "color"} or any(type(pin[field]) is not int or pin[field] < 0 for field in ("x", "y", "color")) for pin in pins):
            raise Fatal("mutation.invariant")
        width, height = pins[-1]["x"] + 1, pins[-1]["y"] + 1
        if len(pins) != width * height or any((pin["x"], pin["y"]) != (at % width, at // width) for at, pin in enumerate(pins)):
            raise Fatal("mutation.invariant")
        return merge_pins(document, [((pin["x"], pin["y"]), min(pin["color"], UNPIN - 1)) for pin in pins])

    if kind == "RestorePins":
        return merge_pins(document, named_words(document, payload, "pins"))
    if kind == "RestrictPixels":
        words = named_words(document, payload, "cells")
        sets = [list(base64.b64decode(entry, validate=True)) for entry in payload["sets"]]
        if any(colors != sorted(set(colors)) for colors in sets):
            raise Fatal("mutation.invariant")
        if any(word >= len(sets) for _, word in words):
            raise Fatal("mutation.invariant")
        palette = len(document["input"]["palette"])
        taken, skipped = {}, 0
        for cell, word in words:
            surviving = [color for color in sets[word] if color < palette]
            usable = takes_set(document, *cell, sets[word])
            skipped += not usable or surviving != sets[word]
            if usable:
                taken[cell] = surviving
        before = document.get("restricted", [])
        kept = [row for row in before if (row["x"], row["y"]) not in taken]
        after = sorted(kept + [{"x": x, "y": y, "color": color} for (x, y), colors in taken.items() for color in colors], key=restriction_order)
        pins = [pin for pin in document.get("pinned", []) if not taken.get((pin["x"], pin["y"])) or pin["color"] in taken[(pin["x"], pin["y"])]]
        released = len(pins) != len(document.get("pinned", []))
        messages = (["mutation.partial"] if skipped else []) + (["mutation.cascade"] if released else [])
        if after == before and not released:
            return document, messages or ["mutation.no-op"]
        if after != before:
            document["restricted"] = after
        if released:
            document["pinned"] = pins
        return document, messages
    raise ValueError("unknown mutation kind " + kind)


UNPIN, KEEP = 65534, 65535


def merge_pins(document, words):
    """📌️ Gives every pixel that can still take it its word; the others are counted, never refused."""
    pins = {(pin["y"], pin["x"]): pin["color"] for pin in document.get("pinned", [])}
    skipped = 0
    for (x, y), word in words:
        if not takes_pin(document, x, y, word):
            skipped += 1
        elif word == UNPIN:
            pins.pop((y, x), None)
        else:
            pins[(y, x)] = word
    after = [{"x": x, "y": y, "color": color} for (y, x), color in sorted(pins.items())]
    partial = ["mutation.partial"] if skipped else []
    if after == document.get("pinned", []):
        return document, partial or ["mutation.no-op"]
    document["pinned"] = after
    return document, partial


def takes_pin(document, x, y, word):
    """🎯️ Whether the pixel is on the output and, for a colour, that colour is in the palette and not excluded there."""
    if x >= document["output"]["width"] or y >= document["output"]["height"]:
        return False
    if word == UNPIN:
        return True
    allowed = colors_at(document, x, y)
    return word < len(document["input"]["palette"]) and (not allowed or word in allowed)


def takes_set(document, x, y, colors):
    """🚧️ Whether the pixel is on the output and the set releases it or keeps a colour of the palette."""
    return x < document["output"]["width"] and y < document["output"]["height"] and (not colors or colors[0] < len(document["input"]["palette"]))


def named_words(document, payload, field):
    """🗜️ The `((x, y), word)` of every rectangle pixel a packed edit names; one byte a word while every word fits, else two."""
    x, y, width, height = (payload[name] for name in ("x", "y", "width", "height"))
    if width < 1 or height < 1:
        raise Fatal("mutation.invariant")
    data = base64.b64decode(payload[field], validate=True)
    if len(data) == width * height:
        words = [KEEP if byte == 255 else UNPIN if byte == 254 else byte for byte in data]
    elif len(data) == width * height * 2:
        words = [int.from_bytes(data[at : at + 2], "little") for at in range(0, len(data), 2)]
    else:
        raise Fatal("mutation.invariant")
    return [((x + at % width, y + at // width), word) for at, word in enumerate(words) if word != KEEP]


def pack_words(words):
    """📤️ Words in the narrow spelling when all of them fit a byte."""
    if all(word < 254 or word >= UNPIN for word in words):
        data = bytes(255 if word == KEEP else 254 if word == UNPIN else word for word in words)
    else:
        data = b"".join(word.to_bytes(2, "little") for word in words)
    return base64.b64encode(data).decode("ascii")


def pin_rectangle(x, y, width, height, changes):
    """📌️ The packed pin edit that gives each `(x, y)` of `changes` its word."""
    words = [changes.get((x + at % width, y + at // width), KEEP) for at in range(width * height)]
    return {"RestorePins": {"x": x, "y": y, "width": width, "height": height, "pins": pack_words(words)}}


def restriction_rectangle(x, y, width, height, changes):
    """🚧️ The packed restriction that gives each `(x, y)` of `changes` its colours, a set reused when one of the last eight is it."""
    sets, words = [], []
    for at in range(width * height):
        colors = changes.get((x + at % width, y + at // width))
        if colors is None:
            words.append(KEEP)
            continue
        entry = base64.b64encode(bytes(colors)).decode("ascii")
        found = next((index for index in range(len(sets) - 1, max(len(sets) - 9, -1), -1) if sets[index] == entry), None)
        if found is None:
            sets.append(entry)
            found = len(sets) - 1
        words.append(found)
    return {"RestrictPixels": {"x": x, "y": y, "width": width, "height": height, "sets": sets, "cells": pack_words(words)}}


def colors_at(document, x, y):
    return [row["color"] for row in document.get("restricted", []) if (row["x"], row["y"]) == (x, y)]


def restriction_order(row):
    """🚧️ Row, column, then colour."""
    return row["y"], row["x"], row["color"]


def solver_refusal(solver):
    """🎛️ Why a solver record is refused, or `None`: a known heuristic, `maxAttempts >= 1`, a non-negative budget, and restart parameters that match the kind — written from the change-solver payload schema."""
    if solver.get("heuristic") not in ("weighted-entropy", "mrv", "scanline"):
        return "heuristic"
    attempts = solver.get("maxAttempts")
    if type(attempts) is not int or not 1 <= attempts <= 4294967295:
        return "maxAttempts"
    budget = solver.get("maxBacktracks")
    if budget is not None and (type(budget) is not int or not 0 <= budget <= 18446744073709551615):
        return "maxBacktracks"
    restart = solver.get("restart") or {}
    kind, base, factor = restart.get("kind"), restart.get("base"), restart.get("factor")
    if kind == "never":
        return "restart" if base is not None or factor is not None else None
    if kind in ("fixed", "luby"):
        return "restart" if type(base) is not int or base < 1 or factor is not None else None
    if kind == "geometric":
        return "restart" if type(base) is not int or base < 1 or isinstance(factor, bool) or not isinstance(factor, (int, float)) or not math.isfinite(factor) or factor <= 1 else None
    return "restart"


def stroke_cells(points):
    """〰️ The first point, then an inclusive Bresenham line to every following point, each cell once."""
    out, seen = [], set()
    if not points:
        return out
    walk = [points[0]]
    for (x, y), (end_x, end_y) in zip(points, points[1:]):
        dx, dy = abs(end_x - x), -abs(end_y - y)
        step_x, step_y = (1 if x < end_x else -1), (1 if y < end_y else -1)
        error = dx + dy
        while True:
            walk.append((x, y))
            if (x, y) == (end_x, end_y):
                break
            doubled = 2 * error
            if doubled >= dy:
                error += dy
                x += step_x
            if doubled <= dx:
                error += dx
                y += step_y
    for cell in walk:
        if cell not in seen:
            seen.add(cell)
            out.append(cell)
    return out


def stroke_extent(document, points):
    """🔲️ The bounding box of the stroke cells inside the sample, with those cells; `None` when none lies inside."""
    inside = [(x, y) for x, y in stroke_cells(points) if x < document["input"]["width"] and y < document["input"]["height"]]
    if not inside:
        return None
    min_x, min_y = min(x for x, _ in inside), min(y for _, y in inside)
    max_x, max_y = max(x for x, _ in inside), max(y for _, y in inside)
    return (min_x, min_y, max_x - min_x + 1, max_y - min_y + 1), inside


def inverse(document, mutation):
    """↩️ The reference's OWN inverse, computed against `before` — never read from the fixture."""
    (kind, payload), = mutation.items()
    if kind == "ChangeSeed":
        return [{"ChangeSeed": {"seed": document["seed"]}}]
    if kind == "ChangeSolver":
        return [{"ChangeSolver": {"solver": json.loads(json.dumps(document["solver"]))}}]
    if kind == "ResizeInput":
        if (payload["width"], payload["height"]) == (document["input"]["width"], document["input"]["height"]):
            return []
        return [
            {"ResizeInput": {"width": document["input"]["width"], "height": document["input"]["height"]}},
            {"SetInputPixels": {"x": 0, "y": 0, "width": document["input"]["width"], "height": document["input"]["height"], "pixels": document["input"]["pixels"]}},
        ]
    if kind == "SetInputPixels":
        buffer = indices(document)
        width, height = payload["width"], payload["height"]
        prior = bytearray()
        for row in range(height):
            start = (payload["y"] + row) * document["input"]["width"] + payload["x"]
            prior += buffer[start : start + width]
        return [{"SetInputPixels": {"x": payload["x"], "y": payload["y"], "width": width, "height": height, "pixels": encode_base64(bytes(prior))}}]
    if kind == "AddPaletteColor":
        return [{"RemovePaletteColor": {"index": payload["index"]}}]
    if kind == "ChangePaletteColor":
        return [{"ChangePaletteColor": {"index": payload["index"], "color": document["input"]["palette"][payload["index"]]}}]
    if kind == "RemovePaletteColor":
        return [{"AddPaletteColor": {"index": payload["index"], "color": document["input"]["palette"][payload["index"]]}}]
    if kind == "ResizeOutput":
        steps = [{"ResizeOutput": dict(document["output"])}]
        for pin in document.get("pinned", []):
            if pin["x"] >= payload["width"] or pin["y"] >= payload["height"]:
                steps.append({"PinPixel": dict(pin)})
        released = {(row["x"], row["y"]) for row in document.get("restricted", []) if row["x"] >= payload["width"] or row["y"] >= payload["height"]}
        if released:
            left, top = min(x for x, _ in released), min(y for _, y in released)
            width, height = max(x for x, _ in released) - left + 1, max(y for _, y in released) - top + 1
            steps.insert(1, restriction_rectangle(left, top, width, height, {cell: colors_at(document, *cell) for cell in released}))
        return steps
    if kind == "ChangeModel":
        model = document["model"]
        restored = {"patternSize": model["patternSize"], "symmetry": model["symmetry"], "periodicInput": model["periodicInput"]}
        if model.get("ground") is not None:
            restored["ground"] = model["ground"]
        return [{"ChangeModel": restored}]
    if kind == "PinPixel":
        if not takes_pin(document, payload["x"], payload["y"], min(payload["color"], UNPIN - 1)):
            return []
        for pin in document.get("pinned", []):
            if (pin["x"], pin["y"]) == (payload["x"], payload["y"]):
                return [] if pin["color"] == payload["color"] else [{"PinPixel": dict(pin)}]
        return [{"UnpinPixel": {"x": payload["x"], "y": payload["y"]}}]

    if kind == "UnpinPixel":
        for pin in document.get("pinned", []):
            if (pin["x"], pin["y"]) == (payload["x"], payload["y"]):
                return [{"PinPixel": dict(pin)}]
        return []
    if kind == "PaintInputStroke":
        extent = stroke_extent(document, [(point["x"], point["y"]) for point in payload["points"]])
        if extent is None:
            return []
        (x, y, width, height), _ = extent
        buffer = indices(document)
        prior = bytearray()
        for row in range(height):
            start = (y + row) * document["input"]["width"] + x
            prior += buffer[start : start + width]
        return [{"SetInputPixels": {"x": x, "y": y, "width": width, "height": height, "pixels": encode_base64(bytes(prior))}}]
    if kind in ("PinSolution", "RestorePins"):
        prior = {(pin["x"], pin["y"]): pin["color"] for pin in document.get("pinned", [])}
        if kind == "PinSolution":
            box = (0, 0, payload["pins"][-1]["x"] + 1, payload["pins"][-1]["y"] + 1)
            wanted = {(pin["x"], pin["y"]): min(pin["color"], UNPIN - 1) for pin in payload["pins"]}
        else:
            box = tuple(payload[name] for name in ("x", "y", "width", "height"))
            wanted = dict(named_words(document, payload, "pins"))
        changes = {cell: prior.get(cell, UNPIN) for cell, word in wanted.items() if word != prior.get(cell, UNPIN) and takes_pin(document, *cell, word)}
        return [pin_rectangle(*box, changes)] if changes else []
    if kind == "RestrictPixels":
        sets = [list(base64.b64decode(entry)) for entry in payload["sets"]]
        palette = len(document["input"]["palette"])
        held = {(pin["x"], pin["y"]): pin["color"] for pin in document.get("pinned", [])}
        changes, pins = {}, {}
        for cell, word in named_words(document, payload, "cells"):
            if not takes_set(document, *cell, sets[word]):
                continue
            surviving = [color for color in sets[word] if color < palette]
            if colors_at(document, *cell) != surviving:
                changes[cell] = colors_at(document, *cell)
            if surviving and cell in held and held[cell] not in surviving:
                pins[cell] = held[cell]
        box = tuple(payload[name] for name in ("x", "y", "width", "height"))
        return ([restriction_rectangle(*box, changes)] if changes else []) + ([pin_rectangle(*box, pins)] if pins else [])
    raise ValueError("unknown mutation kind " + kind)


class Fatal(Exception):
    pass


def moved_lanes(before, after):
    lanes = set()
    for field in ("schema", "seed", "solver", "output", "model"):
        if before.get(field) != after.get(field):
            lanes.add(field)
    if (before["input"]["width"], before["input"]["height"]) != (after["input"]["width"], after["input"]["height"]):
        lanes.add("inputExtent")
    if before["input"]["pixels"] != after["input"]["pixels"]:
        lanes.add("inputPixels")
    if before["input"]["palette"] != after["input"]["palette"]:
        lanes.add("palette")
    if before.get("pinned", []) != after.get("pinned", []):
        lanes.add("pinned")
    if before.get("restricted", []) != after.get("restricted", []):
        lanes.add("restricted")
    return lanes


def declared_lanes(diff):
    """🧭️ The lanes a committed diff declares: the input patch (a resize moves the extent AND relays the pixels), the positional palette delta, scalar lanes and pin rows."""
    lanes = set()
    if diff.get("schema") is not None:
        lanes.add("schema")
    if diff.get("seed") is not None:
        lanes.add("seed")
    if diff.get("solver") is not None:
        lanes.add("solver")
    inputs = diff.get("input") or {}
    if inputs.get("size") is not None:
        lanes.update(("inputExtent", "inputPixels"))
    if inputs.get("writes"):
        lanes.add("inputPixels")
    palette = diff.get("palette") or {}
    if palette.get("removed") or palette.get("inserted") or palette.get("recolored"):
        lanes.add("palette")
    if diff.get("output") is not None:
        lanes.add("output")
    if diff.get("model") is not None:
        lanes.add("model")
    pinned = diff.get("pinned", {})
    if pinned.get("removed") or pinned.get("inserted") or pinned.get("modified"):
        lanes.add("pinned")
    if diff.get("restricted") is not None:
        lanes.add("restricted")
    return lanes


# region 🧭️Adapter
LEAVES = ("before", "mutation", "diff", "outcome", "after")


def variant_of(kind):
    """🐫️ `change-tile-media` → `ChangeTileMedia`, the externally tagged payload's single key."""
    return "".join(word.capitalize() for word in kind.split("-"))


def committed(ctx):
    """🧫️ The committed quintet of this scenario's row, read through the plan's declared fixtures."""
    spec = ctx.doc_json()
    if any(spec["kind"] + "/" not in spec[leaf] for leaf in LEAVES):
        raise AssertionError("scenario %s: the doc string addresses a vector of another kind than %r" % (ctx.scenario["id"], spec["kind"]))
    return {leaf: json.loads(ctx.input_bytes(spec[leaf]).decode("utf-8")) for leaf in LEAVES}


def adapter():
    """🧭️ The platform entry point. The reference answers in the ORACLE role only, by Scenario Outline base id —
    registering it as a subject too would make it its own subject and manufacture a green self-comparison. Every law
    the standalone replay checks is asserted in role, per row, before the parity phase compares the document it answers."""
    from semio_repo_test import Adapter, Outcome

    def answer(document):
        return Outcome(document, raw=json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))

    def mutate_oracle(ctx):
        kind, leaves = ctx.doc_json()["kind"], committed(ctx)
        if list(leaves["mutation"]) != [variant_of(kind)]:
            raise AssertionError("mutate-%s: the committed payload declares %r" % (kind, list(leaves["mutation"])))
        produced, messages = apply_mutation(leaves["before"], leaves["mutation"])
        if produced != leaves["after"]:
            raise AssertionError("mutate-%s: the reference's after-snapshot differs from the committed one" % kind)
        declared = [row["code"] for row in leaves["outcome"].get("messages", [])]
        if sorted(messages) != sorted(declared):
            raise AssertionError("mutate-%s: diagnostics %r differ from the committed %r" % (kind, messages, declared))
        if produced == leaves["before"] and "mutation.no-op" not in declared:
            raise AssertionError("mutate-%s: the vector does not move the document and its outcome declares no no-op" % kind)
        return answer(produced)

    def inverse_oracle(ctx):
        kind, leaves = ctx.doc_json()["kind"], committed(ctx)
        moved, declared = moved_lanes(leaves["before"], leaves["after"]), declared_lanes(leaves["diff"])
        if moved - declared:
            raise AssertionError("inverse-%s: lanes %r moved but the committed diff does not declare them" % (kind, sorted(moved - declared)))
        if declared - moved:
            raise AssertionError("inverse-%s: the committed diff declares lanes %r on which nothing differs" % (kind, sorted(declared - moved)))
        restored, _ = apply_mutation(leaves["before"], leaves["mutation"])
        for step in inverse(leaves["before"], leaves["mutation"]):
            restored, _ = apply_mutation(restored, step)
        if restored != leaves["before"]:
            raise AssertionError("inverse-%s: the reference's own inverse did not restore the before-snapshot" % kind)
        return answer(restored)

    def identity_oracle(ctx):
        uri = ctx.step_input_uris()[0]
        committed_bytes = ctx.input_bytes(uri)
        document = json.loads(committed_bytes.decode("utf-8"))
        buffer = decode_base64(document["input"]["pixels"])
        if len(buffer) != document["input"]["width"] * document["input"]["height"]:
            raise AssertionError("identity-round-trip: the pixel buffer is %d bytes, not width * height" % len(buffer))
        if encode_base64(buffer) != document["input"]["pixels"]:
            raise AssertionError("identity-round-trip: re-encoding the decoded pixel buffer changed it")
        return answer(document)

    return Adapter("python").oracle("mutate", mutate_oracle).oracle("inverse", inverse_oracle).oracle("identity-round-trip", identity_oracle)


# endregion 🧭️Adapter


def read(directory, *leaf):
    with open(os.path.join(directory, *leaf), encoding="utf-8") as handle:
        return json.load(handle)


def pin_rows(diff):
    """📌️ The `(removed, inserted)` pin rows a committed diff names, each with its index."""
    pinned = diff.get("pinned") or {}
    return [(row["id"], row["index"]) for row in pinned.get("removed", [])], [(row["index"], row["row"]) for row in pinned.get("inserted", [])]


def changed_pins(before, after):
    """📌️ The rows that leave `before`, by their index there, and the rows that enter `after`, by their index there."""
    held, kept = before.get("pinned", []), after.get("pinned", [])
    removed = [("%d:%d" % (pin["x"], pin["y"]), index) for index, pin in enumerate(held) if pin not in kept]
    return removed, [(index, pin) for index, pin in enumerate(kept) if pin not in held]


def vectors():
    for kind_dir in sorted(os.listdir(FIXTURES)):
        kind_path = os.path.join(FIXTURES, kind_dir)
        if not os.path.isdir(kind_path):
            continue
        for case_dir in sorted(os.listdir(kind_path)):
            yield kind_dir, case_dir, os.path.join(kind_path, case_dir)


def verify_batch_cases():
    """🧷️ Cross-check the portable assignment laws independently of the committed quintets."""
    fixture = read(os.path.join(SUBSET, "🧬️schema", "🧬️mutations", "🧪️tests", "🧫️pin-batch"), "🔣️.json")
    for case in fixture["semanticCases"]:
        before = json.loads(json.dumps(fixture["document"]))
        before["pinned"] = case["beforePins"]
        try:
            produced, messages = apply_mutation(before, case["mutation"])
        except Fatal as fault:
            if str(fault) != case.get("fault"):
                raise AssertionError(case["id"] + ": unexpected refusal " + str(fault))
            continue
        if "fault" in case:
            raise AssertionError(case["id"] + ": expected refusal")
        expected = json.loads(json.dumps(before))
        expected["pinned"] = case["afterPins"]
        if produced != expected or messages != case["messages"]:
            raise AssertionError(case["id"] + ": independent batch result differs")
        for step in inverse(before, case["mutation"]):
            produced, _ = apply_mutation(produced, step)
        if produced != before:
            raise AssertionError(case["id"] + ": exact pin sequence did not restore")
    return len(fixture["semanticCases"])

def verify_solver_cases():
    """🎛️ Replays every committed change-solver vector and the refusal table through the reference, and — when the third-party `jsonschema` library is importable — validates each committed payload against the published payload schema, requiring every accepted solver to satisfy it (the schema states the structure; the dependent restart rules are the reference's own)."""
    try:
        import jsonschema
    except ImportError:
        jsonschema = None
    schema = read(os.path.join(SUBSET, "🧬️schema", "🧬️mutations", "⚙️change-solver", "🧬️schema"), "🔣️.json")
    default = {"heuristic": "weighted-entropy", "restart": {"kind": "never"}, "maxAttempts": 1}
    accepted = [
        default,
        {"heuristic": "mrv", "maxBacktracks": 0, "restart": {"kind": "fixed", "base": 1}, "maxAttempts": 2},
        {"heuristic": "scanline", "maxBacktracks": 18446744073709551615, "restart": {"kind": "luby", "base": 3}, "maxAttempts": 4294967295},
        {"heuristic": "weighted-entropy", "maxBacktracks": 50, "restart": {"kind": "geometric", "base": 4, "factor": 1.5}, "maxAttempts": 3},
    ]
    refused = [
        {**default, "maxAttempts": 0},
        {**default, "heuristic": "random"},
        {**default, "restart": {"kind": "never", "base": 2}},
        {**default, "restart": {"kind": "fixed"}},
        {**default, "restart": {"kind": "fixed", "base": 0}},
        {**default, "restart": {"kind": "luby", "base": 2, "factor": 2.0}},
        {**default, "restart": {"kind": "geometric", "base": 2}},
        {**default, "restart": {"kind": "geometric", "base": 2, "factor": 1}},
        {**default, "restart": {"kind": "geometric", "base": 2, "factor": float("inf")}},
        {**default, "restart": {"kind": "spiral"}},
        {**default, "maxBacktracks": -1},
    ]
    document = read(os.path.join(FIXTURES, "⚙️change-solver", "⚙️tightens", "📸️snapshot", "⬅️before"), "🔣️.json")
    for solver in accepted:
        if solver_refusal(solver):
            raise AssertionError("solver %r must be accepted" % (solver,))
        produced, _ = apply_mutation(document, {"ChangeSolver": {"solver": solver}})
        if produced["solver"] != solver:
            raise AssertionError("solver %r was not stored verbatim" % (solver,))
        for step in inverse(document, {"ChangeSolver": {"solver": solver}}):
            produced, _ = apply_mutation(produced, step)
        if produced != document:
            raise AssertionError("solver %r: the inverse did not restore the document" % (solver,))
        if jsonschema is not None:
            jsonschema.validate({"solver": solver}, schema)
    for solver in refused:
        if not solver_refusal(solver):
            raise AssertionError("solver %r must be refused" % (solver,))
        try:
            apply_mutation(document, {"ChangeSolver": {"solver": solver}})
        except Fatal:
            pass
        else:
            raise AssertionError("solver %r was applied" % (solver,))
    return len(accepted) + len(refused), jsonschema is not None


def verify_order_cases():
    """🧭️ Python's own sort and set state the row order and the repeated pixel every decoder must reproduce."""
    fixture = read(os.path.join(SUBSET, "🚪️io", "🔀️exchange", "🧫️fixtures"), "🧭️pixel-order.json")
    row_order = lambda row: (row[1], row[0], row[2])
    case = fixture["unordered"]
    for rows, ordered in (("pins", "orderedPins"), ("restrictions", "orderedRestrictions")):
        if sorted(case[rows], key=row_order) != case[ordered]:
            raise AssertionError("unordered %s: the committed order differs" % rows)
    for case in fixture["repeated"]:
        cells = [(x, y) for x, y, _ in case["pins"]] if case["pins"] else [(x, y, color) for x, y, color in case["restrictions"]]
        repeated = sorted({cell[:2] for cell in cells if cells.count(cell) > 1})
        if repeated != [tuple(case["pixel"])]:
            raise AssertionError(case["id"] + ": the committed pixel differs")
        kept_pins = sorted({(x, y): [x, y, color] for x, y, color in case["pins"]}.values(), key=row_order)
        kept_rows = sorted({tuple(row): row for row in case["restrictions"]}.values(), key=row_order)
        if (kept_pins, kept_rows) != (case["keptPins"], case["keptRestrictions"]):
            raise AssertionError(case["id"] + ": the committed reading of a saved document differs")
    return 1 + len(fixture["repeated"])


def verify_retained_cases():
    """🧳️ Validate portable decisions and sample carriers with Pillow's indexed image codec."""
    from PIL import Image
    fixture = read(os.path.join(SUBSET, "🧪️tests", "🧫️fixtures", "🧳️retained"), "🔣️.json")
    for case in fixture["cases"]:
        before = case.get("base", fixture["base"])
        try:
            produced, codes = apply_mutation(before, case["mutation"])
            classification = "noop" if produced == before else "applied"
        except Fatal as fault:
            codes, classification = [str(fault)], "refused"
            produced = before
        if codes != case["expectedCodes"] or classification != case["classification"]:
            raise AssertionError(case["id"] + ": unexpected " + classification + " " + repr(codes))
        pixels = indices(produced)
        image = Image.frombytes("P", (produced["input"]["width"], produced["input"]["height"]), bytes(pixels))
        if image.tobytes() != bytes(pixels):
            raise AssertionError(case["id"] + ": Pillow sample carrier differs")
    return len(fixture["cases"])


def main():
    failures = []
    checked = 0
    for kind_dir, case_dir, path in vectors():
        before = read(path, "📸️snapshot", "⬅️before", "🔣️.json")
        after = read(path, "📸️snapshot", "➡️after", "🔣️.json")
        mutation = read(path, "🦠️mutation", "🔣️.json")
        diff = read(path, "🔺️diff", "🔣️.json")
        outcome = read(path, "🎯️outcome", "🔣️.json")
        label = kind_dir + "/" + case_dir
        try:
            produced, messages = apply_mutation(before, mutation)
        except Fatal as fatal:
            failures.append(label + ": the reference refuses this vector (" + str(fatal) + ")")
            continue
        if produced != after:
            failures.append(label + ": the reference's after-snapshot differs from the committed one")
        declared = [row["code"] for row in outcome.get("messages", [])]
        if sorted(messages) != sorted(declared):
            failures.append(label + ": diagnostics " + repr(messages) + " differ from the committed " + repr(declared))
        restored = produced
        for step in inverse(before, mutation):
            restored, _ = apply_mutation(restored, step)
        if restored != before:
            failures.append(label + ": the reference's own inverse did not restore the before-snapshot")
        if kind_dir.endswith(("restore-pins", "pin-solution", "restrict-pixels")) and pin_rows(diff) != changed_pins(before, after):
            failures.append(label + ": the committed diff does not name exactly the pins that change")
        moved, declared_set = moved_lanes(before, after), declared_lanes(diff)
        if moved - declared_set:
            failures.append(label + ": lanes " + repr(sorted(moved - declared_set)) + " moved but the committed diff does not declare them")
        checked += 1
    for failure in failures:
        print("FAIL " + failure)
    batch_cases = verify_batch_cases()
    solver_cases, schema_checked = verify_solver_cases()
    retained_cases = verify_retained_cases()
    order_cases = verify_order_cases()
    print("checked " + str(checked) + " committed vectors and " + str(batch_cases) + " pin-batch cases and " + str(solver_cases) + " solver cases (jsonschema " + ("checked" if schema_checked else "not installed") + ") and " + str(retained_cases) + " retained/Pillow cases and " + str(order_cases) + " pixel-order cases, " + str(len(failures)) + " failures")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
