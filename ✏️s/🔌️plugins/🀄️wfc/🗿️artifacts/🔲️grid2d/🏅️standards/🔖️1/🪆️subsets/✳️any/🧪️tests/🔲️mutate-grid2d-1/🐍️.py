#!/usr/bin/env python3
"""🐍️ `s.wfc.grid2d` reference — an INDEPENDENT second implementation of the document model and of all
nineteen mutations' diff/apply/inverse semantics, and the replay the `🥒️.feature` scenarios are
measured against.

Nothing here reads the Rust crate: the shapes are transcribed from the normative JSON Schema leaves
under `../../🧬️schema/`, and `apply`/`inverse` re-derive the same answers the Rust `🔺️diff`/`↩️inverse`
leaves compute. Run it directly (`python3 🐍️.py`) to replay every committed quintet under
`../../🧫️fixtures/🧬️mutations/`; it exits non-zero on the first divergence.

Canonical JSON form (asserted by the Rust `every_committed_vector_is_canonical_json` test):
  * keys in Rust struct declaration order, camelCase;
  * every float carries a decimal point (`5` is never canonical for a float-typed field);
  * a tagged enum leads with `kind`;
  * `Option` fields with `skip_serializing_if = "Option::is_none"` are omitted when unset;
  * a diff states EVERY lane, including the untouched ones.
"""
from __future__ import annotations

import pathlib
import sys

import copy
import json
from typing import Any, Callable

SCHEMA = "s.wfc.grid2d"
DIRECTIONS = ("LEFT", "RIGHT", "TOP", "BOTTOM")


#region 🔢 canonical floats
class Float(float):
    """🔢 A float that always prints with a decimal point — the fixed point the canonical test asserts."""


class CanonicalEncoder(json.JSONEncoder):
    def iterencode(self, o, _one_shot=False):
        for chunk in super().iterencode(o, _one_shot):
            yield chunk


def _format_float(value: float) -> str:
    if value != value or value in (float("inf"), float("-inf")):
        raise ValueError("non-finite floats are not canonical document content")
    text = repr(float(value))
    if "e" in text or "E" in text:
        return text
    if "." not in text:
        text += ".0"
    return text


def dumps(value: Any) -> str:
    """🖨️ Canonical pretty JSON: two-space indent, floats with an explicit decimal point."""
    return _dump(value, 0) + "\n"


def _dump(value: Any, depth: int) -> str:
    pad = "  " * depth
    inner = "  " * (depth + 1)
    if isinstance(value, Float):
        return _format_float(value)
    if isinstance(value, bool):
        return "true" if value else "false"
    if value is None:
        return "null"
    if isinstance(value, float):
        return _format_float(value)
    if isinstance(value, int):
        return str(value)
    if isinstance(value, str):
        return json.dumps(value, ensure_ascii=False)
    if isinstance(value, list):
        if not value:
            return "[]"
        rows = ",\n".join(inner + _dump(item, depth + 1) for item in value)
        return "[\n" + rows + "\n" + pad + "]"
    if isinstance(value, dict):
        if not value:
            return "{}"
        rows = ",\n".join(f"{inner}{json.dumps(key, ensure_ascii=False)}: {_dump(item, depth + 1)}" for key, item in value.items())
        return "{\n" + rows + "\n" + pad + "}"
    raise TypeError(f"not canonical JSON content: {value!r}")
#endregion


#region 🧬 document model
def color(r: int, g: int, b: int, a: int = 255) -> dict:
    return {"r": r, "g": g, "b": b, "a": a}


def point(x: float, y: float) -> dict:
    return {"x": Float(x), "y": Float(y)}


def vector_media(paths: list[dict]) -> dict:
    return {"kind": "vector", "paths": paths}


def bitmap_media(width: int, height: int, palette: list[dict], pixels: str) -> dict:
    return {"kind": "bitmap", "width": width, "height": height, "palette": palette, "pixels": pixels}


def path(segments: list[dict], fill: dict | None = None, stroke: dict | None = None, stroke_width: float = 0.2) -> dict:
    out: dict[str, Any] = {"segments": segments}
    if fill is not None:
        out["fill"] = fill
    if stroke is not None:
        out["stroke"] = stroke
    out["strokeWidth"] = Float(stroke_width)
    return out


def tile(tile_id: str, weight: float, media: dict, label: str | None = None) -> dict:
    out: dict[str, Any] = {"id": tile_id}
    if label is not None:
        out["label"] = label
    out["weight"] = Float(weight)
    out["media"] = media
    return out


def rule(rule_id: str, a: str, b: str, direction: str, allowed: bool) -> dict:
    assert direction in DIRECTIONS
    return {"id": rule_id, "tileAId": a, "tileBId": b, "direction": direction, "allowed": allowed}


def pinned(x: int, y: int, tile_id: str) -> dict:
    return {"x": x, "y": y, "tileId": tile_id}


def cell(x: int, y: int) -> dict:
    return {"x": x, "y": y}


def snapshot(*, seed: int, width: int, height: int, cell_width: float, cell_height: float, periodic_x: bool, periodic_y: bool, tiles: list[dict], rules: list[dict], pins: list[dict], masks: list[dict]) -> dict:
    return {
        "schema": SCHEMA,
        "seed": seed,
        "width": width,
        "height": height,
        "cellWidth": Float(cell_width),
        "cellHeight": Float(cell_height),
        "periodicX": periodic_x,
        "periodicY": periodic_y,
        "tiles": sorted(tiles, key=lambda row: row["id"]),
        "rules": sorted(rules, key=lambda row: row["id"]),
        "pinned": sorted(pins, key=lambda row: (row["y"], row["x"])),
        "masked": sorted(masks, key=lambda row: (row["y"], row["x"])),
    }


def cell_id(x: int, y: int) -> str:
    return f"{x},{y}"


def restricted(x: int, y: int, tile_ids: list[str]) -> dict:
    return {"x": x, "y": y, "tileIds": tile_ids}


def rows(removed=None, inserted=None, moved=None, modified=None) -> dict:
    """📂 One list's positional delta: removed ids at their base index, inserted rows at their after index, moved ids, and id-keyed patches."""
    return {"removed": removed or [], "inserted": inserted or [], "moved": moved or [], "modified": modified or []}


EMPTY_DIFF = {
    "schema": None,
    "seed": None,
    "solver": None,
    "width": None,
    "height": None,
    "cellWidth": None,
    "cellHeight": None,
    "periodicX": None,
    "periodicY": None,
    "tiles": rows(),
    "rules": rows(),
    "pinned": rows(),
    "masked": rows(),
    "restricted": rows(),
}


def diff(**lanes: Any) -> dict:
    out = copy.deepcopy(EMPTY_DIFF)
    for key, value in lanes.items():
        assert key in out, key
        out[key] = value
    return out


def removals(base: list[dict], key: Callable[[dict], str], ids: list[str]) -> dict:
    """➖ The removals of `ids`, each at its base index."""
    at = {key(item): index for index, item in enumerate(base)}
    return rows(removed=[{"id": identifier, "index": at[identifier]} for identifier in ids if identifier in at])


def insertion(index: int, row: dict) -> dict:
    """➕ One row inserted at its after-list index."""
    return rows(inserted=[{"index": index, "row": row}])


def tile_patch(**fields: Any) -> dict:
    """🩹 A tile patch: every field present, the unset ones `None`, the label wrapped."""
    return {"weight": fields.get("weight"), "media": fields.get("media"), "symmetry": fields.get("symmetry"), "label": {"value": fields["label"]} if "label" in fields else None}
#endregion


#region 📐 canonical positions
def ordered_index(items: list[dict], key: str, value: str) -> int:
    for index, item in enumerate(items):
        if item[key] > value:
            return index
    return len(items)


def ordered_cell_index(items: list[dict], x: int, y: int) -> int:
    for index, item in enumerate(items):
        if (item["y"], item["x"]) > (y, x):
            return index
    return len(items)
#endregion


#region 🦠 mutations
class Outcome:
    """🎯 What a mutation's diff builder answers: a status, a diagnostic list, and the sparse delta."""

    def __init__(self, status: str, messages: list[dict], delta: dict) -> None:
        self.status = status
        self.messages = messages
        self.delta = delta

    def as_json(self) -> dict:
        out: dict[str, Any] = {"status": self.status}
        if self.messages:
            out["messages"] = self.messages
        return out


def applied(delta: dict, messages: list[dict] | None = None) -> Outcome:
    return Outcome("applied", messages or [], delta)


def fatal(code: str) -> Outcome:
    return Outcome("rejected", [{"level": "fatal", "code": code}], diff())


def rejected(code: str) -> Outcome:
    return Outcome("rejected", [{"level": "error", "code": code}], diff())


def no_op(code: str = "mutation.no-op") -> Outcome:
    return Outcome("no-op", [{"level": "warning", "code": code}], diff())


def hand_states(base: dict) -> dict:
    """🧾 The assignment that reproduces every occupied cell: its pin, its allowed tiles, and `masked` for a hole."""
    out: dict[tuple[int, int], dict] = {}
    state = lambda row: out.setdefault((row["x"], row["y"]), {"x": row["x"], "y": row["y"]})
    for row in base["pinned"]:
        state(row)["pinned"] = row["tileId"]
    for row in base.get("restricted", []):
        state(row)["allowed"] = list(row["tileIds"])
    for row in base["masked"]:
        state(row)["masked"] = True
    return out


def normalized(assignment: dict) -> dict:
    """🧹 Allowed tiles are ascending and duplicate free."""
    out = {key: value for key, value in assignment.items() if value is not None and key != "allowed"}
    if assignment.get("allowed"):
        out["allowed"] = sorted(set(assignment["allowed"]))
    return out


def held_states(base: dict, wanted) -> list[dict]:
    """🧾 The hand states of the masked, pinned or restricted cells `wanted` picks, row-major."""
    states = hand_states(base)
    return [states[key] for key in sorted(states, key=lambda key: (key[1], key[0])) if wanted(states[key])]


def applicable(base: dict, assignment: dict) -> dict | None:
    """🩹 What of an assignment the document can still take: nothing outside the grid, for a pin whose tile is gone or whose cell is a hole, or for a restriction without a tile left."""
    tiles = {row["id"] for row in base["tiles"]}
    at = (assignment["x"], assignment["y"])
    hole = assignment.get("masked", at in {(row["x"], row["y"]) for row in base["masked"]})
    pin = assignment.get("pinned")
    allowed = [tile_id for tile_id in assignment.get("allowed", []) if tile_id in tiles]
    if assignment["x"] >= base["width"] or assignment["y"] >= base["height"] or (pin is not None and (pin not in tiles or hole)) or (assignment.get("allowed") and not allowed):
        return None
    return {**assignment, "allowed": allowed} if "allowed" in assignment else assignment


def previous_states(base: dict, assignments: list[dict]) -> list[dict]:
    """↩️ What undoes the assignments that change something."""
    states = hand_states(base)
    out = []
    for assignment in assignments:
        wanted = normalized(assignment)
        held = dict(states.get((assignment["x"], assignment["y"]), {"x": assignment["x"], "y": assignment["y"]}))
        was = held.pop("masked", False)
        if (held.get("pinned"), held.get("allowed")) != (wanted.get("pinned"), wanted.get("allowed")) or wanted.get("masked", was) != was:
            out.append({**held, "masked": was} if "masked" in wanted else held)
    return out


def _mask_lane(before: list[dict], after: set) -> dict:
    """🕳️ The positional delta between the row-major hole list and the holes `after`."""
    ordered = sorted(after, key=lambda key: (key[1], key[0]))
    held = {(row["x"], row["y"]) for row in before}
    removed = [{"id": cell_id(row["x"], row["y"]), "index": at} for at, row in enumerate(before) if (row["x"], row["y"]) not in after]
    inserted = [{"index": at, "row": cell(*key)} for at, key in enumerate(ordered) if key not in held]
    return rows(removed=removed, inserted=inserted)


def _cell_lane(before: list[dict], after: dict, field: str) -> dict:
    """📂 The canonical positional delta between a row-major cell list and the rows `after` (keyed by `(x, y)`) holds."""
    ordered = [after[key] for key in sorted(after, key=lambda key: (key[1], key[0]))]
    held = {(row["x"], row["y"]): row for row in before}
    removed = [{"id": cell_id(row["x"], row["y"]), "index": at} for at, row in enumerate(before) if (row["x"], row["y"]) not in after]
    inserted = [{"index": at, "row": row} for at, row in enumerate(ordered) if (row["x"], row["y"]) not in held]
    modified = [{"id": cell_id(*key), "patch": {field: after[key][field]}} for key in after if key in held and held[key] != after[key]]
    return rows(removed=removed, inserted=inserted, modified=sorted(modified, key=lambda entry: entry["id"]))


def _find(items: list[dict], key: str, value: str) -> dict | None:
    return next((item for item in items if item[key] == value), None)


def _find_cell(items: list[dict], x: int, y: int) -> dict | None:
    return next((item for item in items if item["x"] == x and item["y"] == y), None)


def build(base: dict, mutation: dict) -> Outcome:
    """🦠 The diff builder — one branch per `Grid2dMutation` variant, mirroring the Rust leaves."""
    (variant, payload), = mutation.items()
    if variant == "ChangeSeed":
        if base["seed"] == payload["seed"]:
            return no_op()
        return applied(diff(seed=payload["seed"]))
    if variant == "ReplaceContent":
        return diff_replace_content(base, payload)
    if variant == "ChangeSolver":
        restart = payload["restart"]
        kind, base_budget, factor = restart["kind"], restart.get("base"), restart.get("factor")
        valid = payload["maxAttempts"] > 0 and ((kind == "never" and base_budget is None and factor is None) or (kind in ("fixed", "luby") and base_budget is not None and base_budget > 0 and factor is None) or (kind == "geometric" and base_budget is not None and base_budget > 0 and factor is not None and factor > 1 and factor < float("inf")))
        if not valid:
            return fatal("mutation.invariant")
        return no_op() if base["solver"] == payload else applied(diff(solver=copy.deepcopy(payload)))
    if variant == "ChangeTileSymmetry":
        found = _find(base["tiles"], "id", payload["id"])
        if not found:
            return rejected("mutation.target-missing")
        if found.get("symmetry", "none") == payload["symmetry"]:
            return no_op()
        return applied(diff(tiles=rows(modified=[{"id": found["id"], "patch": tile_patch(symmetry=payload["symmetry"])}])))
    if variant == "AssignCells":
        cells = payload["cells"]
        tiles = {row["id"] for row in base["tiles"]}
        masked = {(row["x"], row["y"]) for row in base["masked"]}
        pins = {(row["x"], row["y"]): row for row in base["pinned"]}
        narrowed = {(row["x"], row["y"]): row for row in base.get("restricted", [])}
        named: set[tuple[int, int]] = set()
        holes = set(masked)
        displaced = False
        skipped = 0
        for entry in cells:
            at = (entry["x"], entry["y"])
            pin, allowed = entry.get("pinned"), entry.get("allowed", [])
            if at in named or (pin is not None and allowed and pin not in allowed):
                return fatal("mutation.invariant")
            named.add(at)
            entry = applicable(base, entry)
            if entry is None:
                skipped += 1
                continue
            state = normalized(entry)
            if state.get("masked") is True:
                holes.add(at)
            elif state.get("masked") is False:
                holes.discard(at)
            displaced |= at in pins and "pinned" not in state and ("allowed" in state or state.get("masked") is True)
            pins.pop(at, None)
            narrowed.pop(at, None)
            if "pinned" in state:
                pins[at] = pinned(entry["x"], entry["y"], state["pinned"])
            if "allowed" in state:
                narrowed[at] = restricted(entry["x"], entry["y"], state["allowed"])
        delta = diff(pinned=_cell_lane(base["pinned"], pins, "tileId"), restricted=_cell_lane(base.get("restricted", []), narrowed, "tileIds"), masked=_mask_lane(base["masked"], holes))
        messages = ([{"level": "info", "code": "mutation.cascade"}] if displaced else []) + ([{"level": "warning", "code": "mutation.partial"}] if skipped else [])
        if cells and skipped == len(cells):
            return no_op("mutation.partial")
        return no_op() if delta == diff() and not skipped else applied(delta, messages)
    if variant == "ResizeGrid":
        if payload["width"] == 0 or payload["height"] == 0 or payload["width"] > 128 or payload["height"] > 128:
            return fatal("mutation.invariant")
        if base["width"] == payload["width"] and base["height"] == payload["height"]:
            return no_op()
        outside = lambda row: row["x"] >= payload["width"] or row["y"] >= payload["height"]
        pins = [cell_id(row["x"], row["y"]) for row in base["pinned"] if outside(row)]
        masks = [cell_id(row["x"], row["y"]) for row in base["masked"] if outside(row)]
        narrowed = [cell_id(row["x"], row["y"]) for row in base.get("restricted", []) if outside(row)]
        messages = [{"level": "info", "code": "mutation.cascade"}] if pins or masks or narrowed else []
        return applied(diff(width=payload["width"], height=payload["height"], pinned=removals(base["pinned"], lambda row: cell_id(row["x"], row["y"]), pins), masked=removals(base["masked"], lambda row: cell_id(row["x"], row["y"]), masks), restricted=removals(base.get("restricted", []), lambda row: cell_id(row["x"], row["y"]), narrowed)), messages)
    if variant == "ChangeCellSize":
        if payload["cellWidth"] <= 0 or payload["cellHeight"] <= 0:
            return fatal("mutation.invariant")
        if base["cellWidth"] == payload["cellWidth"] and base["cellHeight"] == payload["cellHeight"]:
            return no_op()
        return applied(diff(cellWidth=Float(payload["cellWidth"]), cellHeight=Float(payload["cellHeight"])))
    if variant == "ChangePeriodicity":
        if base["periodicX"] == payload["periodicX"] and base["periodicY"] == payload["periodicY"]:
            return no_op()
        return applied(diff(periodicX=payload["periodicX"], periodicY=payload["periodicY"]))
    if variant == "CreateTile":
        new_tile = payload["tile"]
        if not new_tile["id"]:
            return fatal("mutation.invariant")
        if _find(base["tiles"], "id", new_tile["id"]):
            return fatal("mutation.duplicate-id")
        if not new_tile["weight"] > 0:
            return fatal("mutation.invariant")
        at = ordered_index(base["tiles"], "id", new_tile["id"])
        return applied(diff(tiles=insertion(at, new_tile)))
    if variant == "DeleteTile":
        if not _find(base["tiles"], "id", payload["id"]):
            return rejected("mutation.target-missing")
        rules = [row["id"] for row in base["rules"] if payload["id"] in (row["tileAId"], row["tileBId"])]
        pins = [cell_id(row["x"], row["y"]) for row in base["pinned"] if row["tileId"] == payload["id"]]
        kept = {(row["x"], row["y"]): restricted(row["x"], row["y"], [tile_id for tile_id in row["tileIds"] if tile_id != payload["id"]]) for row in base.get("restricted", [])}
        narrowed = _cell_lane(base.get("restricted", []), {key: row for key, row in kept.items() if row["tileIds"]}, "tileIds")
        messages = [{"level": "info", "code": "mutation.cascade"}] if rules or pins or narrowed != rows() else []
        return applied(diff(tiles=removals(base["tiles"], lambda row: row["id"], [payload["id"]]), rules=removals(base["rules"], lambda row: row["id"], rules), pinned=removals(base["pinned"], lambda row: cell_id(row["x"], row["y"]), pins), restricted=narrowed), messages)
    if variant == "ChangeTileWeight":
        found = _find(base["tiles"], "id", payload["id"])
        if not found:
            return rejected("mutation.target-missing")
        if not payload["weight"] > 0:
            return fatal("mutation.invariant")
        if found["weight"] == payload["weight"]:
            return no_op()
        return applied(diff(tiles=rows(modified=[{"id": found["id"], "patch": tile_patch(weight=Float(payload["weight"]))}])))
    if variant == "ChangeTileMedia":
        found = _find(base["tiles"], "id", payload["id"])
        if not found:
            return rejected("mutation.target-missing")
        if found["media"] == payload["media"]:
            return no_op()
        return applied(diff(tiles=rows(modified=[{"id": found["id"], "patch": tile_patch(media=copy.deepcopy(payload["media"]))}])))
    if variant == "CreateRule":
        new_rule = payload["rule"]
        if not new_rule["id"]:
            return fatal("mutation.invariant")
        if _find(base["rules"], "id", new_rule["id"]):
            return fatal("mutation.duplicate-id")
        for tile_id in (new_rule["tileAId"], new_rule["tileBId"]):
            if not _find(base["tiles"], "id", tile_id):
                return fatal("mutation.invariant")
        if any(row["tileAId"] == new_rule["tileAId"] and row["tileBId"] == new_rule["tileBId"] and row["direction"] == new_rule["direction"] for row in base["rules"]):
            return fatal("mutation.invariant")
        at = ordered_index(base["rules"], "id", new_rule["id"])
        return applied(diff(rules=insertion(at, new_rule)))
    if variant == "DeleteRule":
        if not _find(base["rules"], "id", payload["id"]):
            return rejected("mutation.target-missing")
        return applied(diff(rules=removals(base["rules"], lambda row: row["id"], [payload["id"]])))
    if variant == "PinCell":
        x, y = payload["x"], payload["y"]
        if x >= base["width"] or y >= base["height"]:
            return no_op("mutation.partial")
        if not _find(base["tiles"], "id", payload["tileId"]):
            return no_op("mutation.partial")
        if _find_cell(base["masked"], x, y):
            return no_op("mutation.partial")
        held = _find_cell(base.get("restricted", []), x, y)
        if held and payload["tileId"] not in held["tileIds"]:
            return no_op("mutation.partial")
        row = pinned(x, y, payload["tileId"])
        existing = _find_cell(base["pinned"], x, y)
        if existing == row:
            return no_op()
        lane = rows(modified=[{"id": cell_id(x, y), "patch": {"tileId": payload["tileId"]}}]) if existing else insertion(ordered_cell_index(base["pinned"], x, y), row)
        return applied(diff(pinned=lane))
    if variant == "UnpinCell":
        x, y = payload["x"], payload["y"]
        if not _find_cell(base["pinned"], x, y):
            return no_op("mutation.partial")
        return applied(diff(pinned=removals(base["pinned"], lambda row: cell_id(row["x"], row["y"]), [cell_id(x, y)])))
    if variant == "MaskCell":
        x, y = payload["x"], payload["y"]
        if x >= base["width"] or y >= base["height"]:
            return no_op("mutation.partial")
        if _find_cell(base["masked"], x, y):
            return no_op()
        at = ordered_cell_index(base["masked"], x, y)
        pins = [cell_id(x, y)] if _find_cell(base["pinned"], x, y) else []
        messages = [{"level": "info", "code": "mutation.cascade"}] if pins else []
        return applied(diff(masked=insertion(at, cell(x, y)), pinned=removals(base["pinned"], lambda row: cell_id(row["x"], row["y"]), pins)), messages)
    if variant == "UnmaskCell":
        x, y = payload["x"], payload["y"]
        if not _find_cell(base["masked"], x, y):
            return no_op("mutation.partial")
        return applied(diff(masked=removals(base["masked"], lambda row: cell_id(row["x"], row["y"]), [cell_id(x, y)])))
    if variant == "ChangeTileLabel":
        found = _find(base["tiles"], "id", payload["id"])
        if not found:
            return rejected("mutation.target-missing")
        label = payload.get("label")
        if label is not None and not label.strip():
            return fatal("mutation.invariant")
        if found.get("label") == label:
            return no_op()
        return applied(diff(tiles=rows(modified=[{"id": found["id"], "patch": tile_patch(label=label)}])))
    if variant == "ChangeRule":
        found = _find(base["rules"], "id", payload["id"])
        if not found:
            return rejected("mutation.target-missing")
        if found["direction"] == payload["direction"] and found["allowed"] == payload["allowed"]:
            return no_op()
        if any(row["id"] != found["id"] and row["tileAId"] == found["tileAId"] and row["tileBId"] == found["tileBId"] and row["direction"] == payload["direction"] for row in base["rules"]):
            return fatal("mutation.invariant")
        patch = {"tileAId": None, "tileBId": None, "direction": payload["direction"] if found["direction"] != payload["direction"] else None, "allowed": payload["allowed"] if found["allowed"] != payload["allowed"] else None}
        return applied(diff(rules=rows(modified=[{"id": found["id"], "patch": patch}])))
    raise KeyError(variant)
#endregion


#region 🩹 apply
def _apply_collection(base: list[dict], delta: dict, key: Callable[[dict], str], plain: tuple[str, ...], optional: tuple[str, ...]) -> list[dict]:
    """📂 The positional list-delta apply: removed and moved keys are checked at their base index, inserted and moved rows take their after slots, survivors fill the rest in base order, then the patches write."""
    taken: set[int] = set()
    for entry in delta["removed"] + [{"id": move["id"], "index": move["from"]} for move in delta["moved"]]:
        assert entry["index"] < len(base) and key(base[entry["index"]]) == entry["id"] and entry["index"] not in taken, f"{entry['id']} is not at base index {entry['index']}"
        taken.add(entry["index"])
    slots: list[dict | None] = [None] * (len(base) - len(delta["removed"]) + len(delta["inserted"]))
    for entry in delta["inserted"]:
        assert entry["index"] < len(slots) and slots[entry["index"]] is None, f"no free after slot {entry['index']}"
        slots[entry["index"]] = copy.deepcopy(entry["row"])
    for move in delta["moved"]:
        slots[move["to"]] = base[move["from"]]
    survivors = iter([item for at, item in enumerate(base) if at not in taken])
    items = [slot if slot is not None else next(survivors) for slot in slots]
    assert len({key(item) for item in items}) == len(items), "two rows carry the same key"
    for entry in delta["modified"]:
        at = next(position for position, item in enumerate(items) if key(item) == entry["id"])
        row = dict(items[at])
        for name in plain:
            if entry["patch"].get(name) is not None:
                if name == "symmetry" and entry["patch"][name] == "none":
                    row.pop(name, None)
                else:
                    row[name] = copy.deepcopy(entry["patch"][name])
        for name in optional:
            if entry["patch"].get(name) is not None:
                if entry["patch"][name]["value"] is None:
                    row.pop(name, None)
                else:
                    row[name] = entry["patch"][name]["value"]
        items[at] = row
    return items


def apply(base: dict, delta: dict) -> dict:
    out = copy.deepcopy(base)
    for scalar in ("schema", "seed", "solver", "width", "height", "cellWidth", "cellHeight", "periodicX", "periodicY"):
        if delta[scalar] is not None:
            out[scalar] = delta[scalar]
    out["tiles"] = _apply_collection(out["tiles"], delta["tiles"], lambda row: row["id"], ("weight", "media", "symmetry"), ("label",))
    out["rules"] = _apply_collection(out["rules"], delta["rules"], lambda row: row["id"], ("tileAId", "tileBId", "direction", "allowed"), ())
    out["pinned"] = _apply_collection(out["pinned"], delta["pinned"], lambda row: cell_id(row["x"], row["y"]), ("tileId",), ())
    out["masked"] = _apply_collection(out["masked"], delta["masked"], lambda row: cell_id(row["x"], row["y"]), (), ())
    narrowed = _apply_collection(out.pop("restricted", []), delta["restricted"], lambda row: cell_id(row["x"], row["y"]), ("tileIds",), ())
    if narrowed:
        out["restricted"] = narrowed
    return out


CONTENT_FIELDS = ("seed", "solver", "width", "height", "cellWidth", "cellHeight", "periodicX", "periodicY", "tiles", "rules", "pinned", "masked", "restricted")
CONTENT_LISTS = ("tiles", "rules", "pinned", "masked", "restricted")
MAX_EXTENT = 128


def content_of(document: dict) -> dict:
    """📦️ Everything a document holds besides its schema."""
    return {field: copy.deepcopy(document.get(field, []) if field in CONTENT_LISTS else document[field]) for field in CONTENT_FIELDS}


def _repeats(keys: list) -> bool:
    return len(keys) != len(set(keys))


def content_broken(content: dict) -> bool:
    """🚧️ Whether replacement content breaks an invariant of the document."""
    cells = {name: [(row["x"], row["y"]) for row in content[name]] for name in ("pinned", "masked", "restricted")}
    tiles = [tile["id"] for tile in content["tiles"]]
    if not (1 <= content["width"] <= MAX_EXTENT and 1 <= content["height"] <= MAX_EXTENT) or content["solver"]["maxAttempts"] < 1:
        return True
    if any(_repeats(keys) for keys in [tiles, [rule["id"] for rule in content["rules"]], *cells.values(), [(rule["tileAId"], rule["tileBId"], rule["direction"]) for rule in content["rules"]]]):
        return True
    inside = all(x < content["width"] and y < content["height"] for keys in cells.values() for x, y in keys)
    return (
        not inside
        or any(tile["weight"] <= 0 or not tile["id"] for tile in content["tiles"])
        or any(not {rule["tileAId"], rule["tileBId"]} <= set(tiles) for rule in content["rules"])
        or any(row["tileId"] not in tiles or (row["x"], row["y"]) in cells["masked"] for row in content["pinned"])
        or any(not row["tileIds"] or row["tileIds"] != sorted(set(row["tileIds"])) or not set(row["tileIds"]) <= set(tiles) for row in content["restricted"])
        or any((pin["x"], pin["y"]) == (row["x"], row["y"]) and pin["tileId"] not in row["tileIds"] for pin in content["pinned"] for row in content["restricted"])
    )


def diff_replace_content(document: dict, payload: dict) -> Outcome:
    """🔁️ Every held row is removed and every carried row is inserted."""
    content = payload["content"]
    if content_broken(content):
        return rejected("mutation.invariant")
    held = content_of(document)
    if held == content:
        return no_op()
    lanes: dict[str, Any] = {}
    for field in CONTENT_FIELDS:
        if field not in CONTENT_LISTS and held[field] != content[field]:
            lanes[field] = content[field]
    for field in CONTENT_LISTS:
        keys = [row["id"] if field in ("tiles", "rules") else f'{row["x"]},{row["y"]}' for row in held[field]]
        lanes[field] = rows(removed=[{"id": key, "index": at} for at, key in enumerate(keys)], inserted=[{"index": at, "row": row} for at, row in enumerate(content[field])])
    return applied(diff(**lanes))


def inverse(base: dict, mutation: dict) -> list[dict]:
    """↩️ The inverse mutation list, mirroring the Rust `↩️inverse` leaves."""
    (variant, payload), = mutation.items()
    if variant == "ChangeSeed":
        return [{"ChangeSeed": {"seed": base["seed"]}}]
    if variant == "ChangeSolver":
        return [{"ChangeSolver": copy.deepcopy(base["solver"])}]
    if variant == "ChangeTileSymmetry":
        found = _find(base["tiles"], "id", payload["id"])
        return [{"ChangeTileSymmetry": {"id": payload["id"], "symmetry": found.get("symmetry", "none")}}] if found else []
    if variant == "ReplaceContent":
        return [] if content_of(base) == payload["content"] else [{"ReplaceContent": {"content": content_of(base)}}]
    if variant == "AssignCells":
        wanted = [applicable(base, entry) for entry in payload["cells"]]
        changed = previous_states(base, [entry for entry in wanted if entry is not None])
        return [{"AssignCells": {"cells": changed}}] if changed else []
    if variant == "ResizeGrid":
        if base["width"] == payload["width"] and base["height"] == payload["height"]:
            return []
        outside = lambda row: row["x"] >= payload["width"] or row["y"] >= payload["height"]
        steps: list[dict] = [{"ResizeGrid": {"width": base["width"], "height": base["height"]}}]
        held = held_states(base, outside)
        if held:
            steps.append({"AssignCells": {"cells": held}})
        return steps
    if variant == "ChangeCellSize":
        return [{"ChangeCellSize": {"cellWidth": base["cellWidth"], "cellHeight": base["cellHeight"]}}]
    if variant == "ChangePeriodicity":
        return [{"ChangePeriodicity": {"periodicX": base["periodicX"], "periodicY": base["periodicY"]}}]
    if variant == "CreateTile":
        if _find(base["tiles"], "id", payload["tile"]["id"]):
            return []
        return [{"DeleteTile": {"id": payload["tile"]["id"]}}]
    if variant == "DeleteTile":
        found = _find(base["tiles"], "id", payload["id"])
        if not found:
            return []
        steps: list[dict] = [{"CreateTile": {"tile": copy.deepcopy(found)}}]
        steps += [{"CreateRule": {"rule": copy.deepcopy(row)}} for row in base["rules"] if payload["id"] in (row["tileAId"], row["tileBId"])]
        held = held_states(base, lambda state: state.get("pinned") == payload["id"] or payload["id"] in state.get("allowed", []))
        if held:
            steps.append({"AssignCells": {"cells": held}})
        return steps
    if variant == "ChangeTileWeight":
        found = _find(base["tiles"], "id", payload["id"])
        return [{"ChangeTileWeight": {"id": payload["id"], "weight": found["weight"]}}] if found else []
    if variant == "ChangeTileMedia":
        found = _find(base["tiles"], "id", payload["id"])
        return [{"ChangeTileMedia": {"id": payload["id"], "media": copy.deepcopy(found["media"])}}] if found else []
    if variant == "CreateRule":
        if _find(base["rules"], "id", payload["rule"]["id"]):
            return []
        return [{"DeleteRule": {"id": payload["rule"]["id"]}}]
    if variant == "DeleteRule":
        found = _find(base["rules"], "id", payload["id"])
        return [{"CreateRule": {"rule": copy.deepcopy(found)}}] if found else []
    if variant == "PinCell":
        existing = _find_cell(base["pinned"], payload["x"], payload["y"])
        if existing and existing["tileId"] == payload["tileId"]:
            return []
        if existing:
            return [{"PinCell": {"x": existing["x"], "y": existing["y"], "tileId": existing["tileId"]}}]
        return [{"UnpinCell": {"x": payload["x"], "y": payload["y"]}}]
    if variant == "UnpinCell":
        existing = _find_cell(base["pinned"], payload["x"], payload["y"])
        return [{"PinCell": {"x": existing["x"], "y": existing["y"], "tileId": existing["tileId"]}}] if existing else []
    if variant == "MaskCell":
        if _find_cell(base["masked"], payload["x"], payload["y"]):
            return []
        steps: list[dict] = [{"UnmaskCell": {"x": payload["x"], "y": payload["y"]}}]
        existing = _find_cell(base["pinned"], payload["x"], payload["y"])
        if existing:
            steps.append({"PinCell": {"x": existing["x"], "y": existing["y"], "tileId": existing["tileId"]}})
        return steps
    if variant == "UnmaskCell":
        if not _find_cell(base["masked"], payload["x"], payload["y"]):
            return []
        return [{"MaskCell": {"x": payload["x"], "y": payload["y"]}}]
    if variant == "ChangeTileLabel":
        found = _find(base["tiles"], "id", payload["id"])
        if not found:
            return []
        return [{"ChangeTileLabel": {"id": payload["id"], **({"label": found["label"]} if found.get("label") is not None else {})}}]
    if variant == "ChangeRule":
        found = _find(base["rules"], "id", payload["id"])
        return [{"ChangeRule": {"id": payload["id"], "direction": found["direction"], "allowed": found["allowed"]}}] if found else []
    raise KeyError(variant)
#endregion


#region 🧭️ adapter
LEAVES = ("before", "mutation", "diff", "outcome", "after")


def variant_of(kind: str) -> str:
    """🐫️ `change-cell-size` → `ChangeCellSize`, the externally tagged payload's single key."""
    return "".join(word.capitalize() for word in kind.split("-"))


def committed(ctx: Any) -> dict:
    """🧫️ The committed quintet of this scenario's row, read through the plan's declared fixtures."""
    spec = ctx.doc_json()
    if spec["kind"] != ctx.row():
        raise AssertionError(f"scenario {ctx.scenario['id']}: the doc string names {spec['kind']!r}")
    return {leaf: json.loads(ctx.input_bytes(spec[leaf]).decode("utf-8")) for leaf in LEAVES}


def adapter() -> Any:
    """🧭️ The platform entry point. The reference answers in the ORACLE role only, by Scenario Outline base id —
    registering it as a subject too would make it its own subject and manufacture a green self-comparison. Every law
    `replay()` checks is asserted in role, per row, before the parity phase compares the document it answers."""
    from semio_repo_test import Adapter, Outcome as HostOutcome

    def answer(document: dict) -> Any:
        return HostOutcome(document, raw=json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))

    def mutate_oracle(ctx: Any) -> Any:
        kind, leaves = ctx.row(), committed(ctx)
        if list(leaves["mutation"]) != [variant_of(kind)]:
            raise AssertionError(f"mutate-{kind}: the committed payload declares {list(leaves['mutation'])!r}")
        rebuilt = build(leaves["before"], leaves["mutation"])
        if json.loads(dumps(rebuilt.delta)) != leaves["diff"]:
            raise AssertionError(f"mutate-{kind}: the reference diff differs from the committed 🔺️diff")
        if json.loads(dumps(rebuilt.as_json())) != leaves["outcome"]:
            raise AssertionError(f"mutate-{kind}: the reference outcome differs from the committed 🎯️outcome")
        after = apply(leaves["before"], leaves["diff"])
        if after != leaves["after"]:
            raise AssertionError(f"mutate-{kind}: the diff does not carry before to the committed after-snapshot")
        if after == leaves["before"] and rebuilt.status != "no-op":
            raise AssertionError(f"mutate-{kind}: the vector does not move the document and its outcome declares no no-op")
        return answer(after)

    def inverse_oracle(ctx: Any) -> Any:
        kind, leaves = ctx.row(), committed(ctx)
        restored = apply(leaves["before"], leaves["diff"])
        for step in inverse(leaves["before"], leaves["mutation"]):
            restored = apply(restored, build(restored, step).delta)
        if restored != leaves["before"]:
            raise AssertionError(f"inverse-{kind}: the reference's own inverse did not restore the before-snapshot")
        return answer(restored)

    return Adapter("python").oracle("mutate", mutate_oracle).oracle("inverse", inverse_oracle)
#endregion


#region 🔁️ replay
FIXTURES = pathlib.Path(__file__).resolve().parents[2] / "🧪️tests/🧫️fixtures/🧬️mutations"

VECTORS = [
    ("change-seed", "🎲️change-seed", "🎲️reseeds"),
    ("assign-cells", "🖐️assign-cells", "🖐️assigns"),
    ("assign-cells", "🖐️assign-cells", "⏭️skips-a-masked-cell"),
    ("replace-content", "🔁️replace-content", "🔁️loads-another-document"),
    ("resize-grid", "📐️resize-grid", "📐️shrinks"),
    ("change-cell-size", "📏️change-cell-size", "📏️widens-every-cell"),
    ("change-periodicity", "🔁️change-periodicity", "🔁️wraps-the-x-axis"),
    ("create-tile", "🌱️create-tile", "🌱️inserts"),
    ("delete-tile", "🗑️delete-tile", "🗑️removes"),
    ("change-tile-weight", "⚖️change-tile-weight", "⚖️biases"),
    ("change-tile-media", "🎨️change-tile-media", "🎨️redraws"),
    ("create-rule", "🚦️create-rule", "🚦️lets"),
    ("delete-rule", "❌delete-rule", "❌️forbids"),
    ("pin-cell", "📌️pin-cell", "📌️fixes"),
    ("unpin-cell", "📍️unpin-cell", "📍️releases"),
    ("mask-cell", "🕳️mask-cell", "🕳️cuts"),
    ("unmask-cell", "🔳️unmask-cell", "🔳️puts"),
    ("change-tile-label", "📛️change-tile-label", "📛️relabels"),
    ("change-rule", "🔀️change-rule", "🔀️forbids"),
    ("change-solver", "🎛️change-solver", "🎛️retunes-the-solve"),
    ("change-tile-symmetry", "🪞️change-tile-symmetry", "🪞️classifies"),

]


def load(root: pathlib.Path, *parts: str) -> object:
    return json.loads((root.joinpath(*parts)).read_text(encoding="utf-8"))


def replay_largest_shrink() -> int:
    """🕳️ The largest fully masked grid, shrunk, undone and redone."""
    case = load(pathlib.Path(__file__).resolve().parents[2], "🧬️schema/🧬️mutations/🧪️tests/🧫️fixtures/🎞️largest-shrink.json")
    before = {"width": case["width"], "height": case["height"], "tiles": [], "rules": [], "pinned": [], "restricted": [], "masked": [cell(x, y) for y in range(case["height"]) for x in range(case["width"])]}
    mutation = {"ResizeGrid": {"width": case["shrunkWidth"], "height": case["shrunkHeight"]}}
    steps = inverse(before, mutation)
    failures = int(len(before["masked"]) != case["maskedBefore"] or len(steps) != case["inverseRows"])
    for _ in range(2):
        shrunk = apply(before, build(before, mutation).delta)
        restored = shrunk
        for step in steps:
            restored = apply(restored, build(restored, step).delta)
        failures += int(len(shrunk["masked"]) != case["maskedAfter"] or restored["masked"] != before["masked"] or (restored["width"], restored["height"]) != (case["width"], case["height"]))
    if failures:
        print("FAIL resize-grid/largest-shrink")
    return failures


def replay() -> int:
    failures = replay_largest_shrink()
    for kind, directory, case in VECTORS:
        root = FIXTURES / directory / case
        before = load(root, "📸️snapshot/⬅️before/🔣️.json")
        after = load(root, "📸️snapshot/➡️after/🔣️.json")
        delta = load(root, "🔺️diff/🔣️.json")
        outcome = load(root, "🎯️outcome/🔣️.json")
        mutation = load(root, "🦠️mutation/🔣️.json")
        produced = apply(before, delta)
        if produced != after:
            print(f"FAIL {kind}/{case}: committed diff does not carry before to after")
            failures += 1
        rebuilt = build(before, mutation)
        if json.loads(dumps(rebuilt.delta)) != delta:
            print(f"FAIL {kind}/{case}: reference diff differs from the committed diff")
            failures += 1
        if json.loads(dumps(rebuilt.as_json())) != outcome:
            print(f"FAIL {kind}/{case}: reference outcome differs from the committed outcome")
            failures += 1
        restored = produced
        for step in inverse(before, mutation):
            restored = apply(restored, build(restored, step).delta)
        if restored != before:
            print(f"FAIL {kind}/{case}: inverse did not restore the before-snapshot")
            failures += 1
    print(f"{len(VECTORS)} vectors replayed, {failures} failure(s)")
    return failures
#endregion


if __name__ == "__main__":
    raise SystemExit(1 if replay() else 0)
