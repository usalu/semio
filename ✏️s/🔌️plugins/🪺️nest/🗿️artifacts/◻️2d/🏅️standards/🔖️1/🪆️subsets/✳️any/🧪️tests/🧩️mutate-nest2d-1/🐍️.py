#!/usr/bin/env python3
"""🪺️ An independent Python second implementation of the `s.nest.nest2d` document and its thirteen mutations.

It is written from the frozen schema table, never from the Rust sources. Run it directly to replay every committed
vector below `🧫️fixtures/🧬️mutations`; it exits non-zero on the first divergence.
"""

from __future__ import annotations

import copy
import hashlib
import struct
import json
import math
import pathlib
import sys

KINDS = (
    "create-part",
    "delete-part",
    "change-part",
    "create-stock",
    "delete-stock",
    "change-stock",
    "change-rules",
    "move-placements",
    "set-placements",
    "pin-placements",
    "unpin-placements",
    "unplace-placements",
    "replace-content",
    "set-part-quantity", "set-stock-quantity", "resize-stock", "change-placement", "change-linear",
    "begin-linear-result", "append-linear-result", "seal-linear-result", "clear-linear-stage", "truncate-linear-stage", "unseal-linear-result",
)

PART_PATCH = ("outline", "holes", "quantity", "priority", "value", "orientation", "mirrorable", "allowedStockIds")
PART_OPTIONAL = ("label", "grainDegrees", "material", "thickness", "spacing", "group", "minimumGrade")
STOCK_PATCH = ("outline", "holes", "zones", "quantity", "cost", "remnant", "margin")
STOCK_OPTIONAL = ("label", "material", "thickness", "grainDegrees")
PLACEMENT_PATCH = ("stockId", "stockCopy", "pose", "pinned")


class Refused(Exception):
    """🚫️ A mutation that changes nothing and names why."""

    def __init__(self, code: str) -> None:
        super().__init__(code)
        self.code = code


def variant(kind: str) -> str:
    return "".join(word.capitalize() for word in kind.split("-"))


def kind_of(mutation: dict) -> str:
    (name,) = mutation
    return next(kind for kind in KINDS if variant(kind) == name)


def key_of(row: dict) -> tuple:
    return (row["partId"], row["copy"])


def key_text(row: dict) -> str:
    return "%s#%d" % key_of(row)


def area(contour: dict) -> float:
    def cross(a, b):
        return a[0] * b[1] - a[1] * b[0]

    total = 0.0
    current = contour["start"]
    for segment in contour["segments"]:
        ((tag, body),) = segment.items()
        target = body["to"]
        if tag == "Cubic":
            p0, p1, p2, p3 = current, body["control1"], body["control2"], target
            total += (6 * cross(p0, p1) + 3 * cross(p0, p2) + cross(p0, p3) + 3 * cross(p1, p2) + 3 * cross(p1, p3) + 6 * cross(p2, p3)) / 20
        else:
            total += cross(current, target) / 2
            if tag == "Arc":
                sweep = 4 * math.atan(body["bulge"])
                half = math.sin(sweep / 2)
                if half:
                    radius = math.dist(current, target) / (2 * half)
                    total += radius * radius * (sweep - math.sin(sweep)) / 2
        current = target
    return total + cross(current, contour["start"]) / 2


def check_contour(contour: dict) -> None:
    current = contour["start"]
    for segment in contour["segments"]:
        ((tag, body),) = segment.items()
        if tag == "Arc" and body["bulge"] and body["to"] == current:
            raise Refused("mutation.invariant")
        current = body["to"]
    if not contour["segments"] or not abs(area(contour)) > 1e-9:
        raise Refused("mutation.invariant")


def require(condition: bool, code: str = "mutation.invariant") -> None:
    if not condition:
        raise Refused(code)


def check_part(part: dict) -> None:
    require(bool(part["id"]) and part["quantity"] >= 1)
    check_contour(part["outline"])
    for hole in part["holes"]:
        check_contour(hole)
    orientation = part["orientation"]
    if isinstance(orientation, dict):
        ((tag, body),) = orientation.items()
        require(body["degrees"] > 0 if tag == "Step" else len(body["degrees"]) > 0)
    require(part.get("thickness", 0) >= 0 and part.get("spacing", 0) >= 0)
    require(len(set(part["allowedStockIds"])) == len(part["allowedStockIds"]))


def check_stock(stock: dict) -> None:
    require(bool(stock["id"]) and stock["quantity"] >= 1)
    ((tag, body),) = stock["outline"].items()
    if tag == "Rectangle":
        require(body["width"] > 0 and body["height"] > 0)
    else:
        check_contour(body)
    for hole in stock["holes"]:
        check_contour(hole)
    ids = [zone["id"] for zone in stock["zones"]]
    require(ids == sorted(set(ids)))
    for zone in stock["zones"]:
        check_contour(zone["outline"])
    require(stock["cost"] >= 0 and stock.get("thickness", 0) >= 0 and all(side >= 0 for side in stock["margin"].values()))


def find(rows: list, identity: str) -> dict:
    for row in rows:
        if row["id"] == identity:
            return row
    raise Refused("mutation.target-missing")


def check_placement(document: dict, placement: dict) -> None:
    part = find(document["parts"], placement["partId"])
    stock = find(document["stock"], placement["stockId"])
    require(placement["copy"] < part["quantity"] and placement["stockCopy"] < stock["quantity"])


def check_placements(document: dict, placements: list) -> None:
    require(len({key_of(row) for row in placements}) == len(placements))
    for row in placements:
        check_placement(document, row)


def check_document(document: dict) -> None:
    for name, check in (("parts", check_part), ("stock", check_stock)):
        ids = [row["id"] for row in document[name]]
        require(ids == sorted(set(ids)))
        for row in document[name]:
            check(row)
    require(document["rules"]["spacing"] >= 0 and document["rules"]["kerf"] >= 0)
    keys = [key_of(row) for row in document["placements"]]
    require(keys == sorted(set(keys)))
    check_placements(document, document["placements"])


def upsert(rows: list, row: dict, key) -> list:
    return sorted([other for other in rows if key(other) != key(row)] + [row], key=key)


def placed(document: dict, keys: list) -> list:
    require(len({key_of(key) for key in keys}) == len(keys))
    rows = {key_of(row): row for row in document["placements"]}
    require(all(key_of(key) in rows for key in keys), "mutation.target-missing")
    return [rows[key_of(key)] for key in keys]


def valid_linear(plan):
    curve, elements, gap = plan["curve"], plan["elements"], plan["gap"]
    if not 2 <= len(curve) <= 10000 or len(elements) > 20000 or not math.isfinite(gap) or gap < 0: return False
    ends = []
    for a, b in zip(curve, curve[1:]):
        length = math.dist(a, b)
        if not math.isfinite(length) or length <= 0: return False
        end = (ends[-1] if ends else 0) + length
        if not math.isfinite(end) or (ends and end <= ends[-1]): return False
        ends.append(end)
    keys, pins = set(), []
    for row in elements:
        key = key_of(row); size = math.dist(row["start"], row["end"])
        if not key[0] or key in keys or not math.isfinite(size) or size <= 0: return False
        keys.add(key)
        distance = row.get("pinnedDistance")
        if distance is not None:
            if not math.isfinite(distance): return False
            index = next((i for i, end in enumerate(ends) if end > distance), len(ends))
            if index == len(ends): return False
            offset = ends[index - 1] if index else 0
            if distance - offset < size / 2 or ends[index] - distance < size / 2: return False
            pins.append((distance - size / 2, distance + size / 2))
    pins.sort()
    return all(a[1] + gap <= b[0] for a, b in zip(pins, pins[1:]))


def linear_source(plan):
    h = hashlib.sha256(b"semio.nest.linear.v1\0")
    def u64(n): h.update(struct.pack(">Q", n))
    def f64(n): h.update(struct.pack(">d", 0.0 if n == 0 else n))
    def point(p):
        for n in p: f64(n)
    u64(len(plan["curve"]))
    for p in plan["curve"]: point(p)
    u64(len(plan["elements"]))
    for row in plan["elements"]:
        name = row["partId"].encode(); u64(len(name)); h.update(name); h.update(struct.pack(">I", row["copy"]))
        point(row["start"]); point(row["end"])
        pin = row.get("pinnedDistance")
        h.update(bytes([pin is not None]))
        if pin is not None: f64(pin)
    f64(plan["gap"])
    return "linear-v1:" + h.hexdigest()


def linear_result_id(placements, unplaced):
    h = hashlib.sha256(b"semio.nest.linear-result.v1\0")
    def u64(n): h.update(struct.pack(">Q", n))
    def key(row):
        name = row["partId"].encode(); u64(len(name)); h.update(name); h.update(struct.pack(">I", row["copy"]))
    u64(len(placements))
    for row in placements:
        key(row["instance"])
        for n in [row["distance"], *row["translation"], row["angle"]]: h.update(struct.pack(">d", 0.0 if n == 0 else n))
    u64(len(unplaced))
    for row in unplaced: key(row)
    return "linear-result-v1:" + h.hexdigest()


def linear_batch(plan, offset, placed, missing):
    elements = plan["elements"][offset:offset + len(placed) + len(missing)]
    if len(elements) != len(placed) + len(missing): return False
    p = m = 0
    for item in elements:
        key = (item["partId"], item["copy"])
        if p < len(placed) and key_of(placed[p]["instance"]) == key:
            if not all(math.isfinite(x) for x in [placed[p]["distance"], *placed[p]["translation"], placed[p]["angle"]]): return False
            p += 1
        elif m < len(missing) and key_of(missing[m]) == key: m += 1
        else: return False
    return p == len(placed) and m == len(missing)


def linear_result_matches(plan, result):
    curve = plan["curve"]
    ends = []
    for a, b in zip(curve, curve[1:]):
        length = math.dist(a, b)
        if not math.isfinite(length) or length <= 0: return False
        ends.append((ends[-1] if ends else 0) + length)
    if not ends or not math.isfinite(plan["gap"]) or plan["gap"] < 0: return False
    elements = {key_of(row): row for row in plan["elements"]}
    if len(elements) != len(plan["elements"]): return False
    intervals = []
    def near(a, b): return math.isfinite(a) and math.isfinite(b) and abs(a - b) <= 1e-9 * max(abs(a), abs(b), 1.0)
    for row in result["placements"]:
        element = elements.pop(key_of(row["instance"]), None)
        if element is None: return False
        start, end = element["start"], element["end"]
        size = math.dist(start, end); distance = row["distance"]
        if not math.isfinite(size) or size <= 0 or not math.isfinite(distance): return False
        pin = element.get("pinnedDistance")
        if pin is not None and not near(pin, distance): return False
        index = next((i for i, value in enumerate(ends) if value > distance), len(ends))
        if index == len(ends): return False
        offset = ends[index - 1] if index else 0
        if distance - offset < size / 2 or ends[index] - distance < size / 2: return False
        a, b = curve[index:index + 2]; t = (distance - offset) / (ends[index] - offset)
        center = [a[j] + t * (b[j] - a[j]) for j in (0, 1)]
        angle = math.atan2(b[1] - a[1], b[0] - a[0]) - math.atan2(end[1] - start[1], end[0] - start[0])
        source = [(start[j] + end[j]) / 2 for j in (0, 1)]
        c, s = math.cos(angle), math.sin(angle)
        translation = [center[0] - (c * source[0] - s * source[1]), center[1] - (s * source[0] + c * source[1])]
        if not near(angle, row["angle"]) or not all(near(a, b) for a, b in zip(translation, row["translation"])): return False
        intervals.append((distance - size / 2, distance + size / 2))
    for key in result["unplaced"]:
        element = elements.pop(key_of(key), None)
        if element is None or element.get("pinnedDistance") is not None: return False
    intervals.sort()
    return not elements and all(a[1] + plan["gap"] <= b[0] for a, b in zip(intervals, intervals[1:]))


def stage_matches(plan, stage):
    result = stage["result"]
    return valid_linear(plan) and bool(stage["runId"]) and stage["source"] == linear_source(plan) and stage["placementTotal"] + stage["unplacedTotal"] == len(plan["elements"]) and len(result["placements"]) <= stage["placementTotal"] and len(result["unplaced"]) <= stage["unplacedTotal"] and linear_batch(plan, 0, result["placements"], result["unplaced"])


def successor(document: dict, mutation: dict) -> dict:
    """🔮️ The document after `mutation`, or `Refused`."""
    kind = kind_of(mutation)
    payload = mutation[variant(kind)]
    after = copy.deepcopy(document)
    if kind in ("create-part", "create-stock"):
        noun, name, check = ("part", "parts", check_part) if kind == "create-part" else ("stock", "stock", check_stock)
        row = payload[noun]
        check(row)
        require(all(other["id"] != row["id"] for other in after[name]))
        after[name] = upsert(after[name], row, lambda item: item["id"])
    elif kind in ("delete-part", "delete-stock"):
        name, column = ("parts", "partId") if kind == "delete-part" else ("stock", "stockId")
        find(after[name], payload["id"])
        after[name] = [row for row in after[name] if row["id"] != payload["id"]]
        after["placements"] = [row for row in after["placements"] if row[column] != payload["id"]]
    elif kind == "change-part":
        noun, name, check, column, copies = "part", "parts", check_part, "partId", "copy"
        row = payload[noun]
        find(after[name], row["id"])
        check(row)
        after[name] = upsert(after[name], row, lambda item: item["id"])
        after["placements"] = [item for item in after["placements"] if item[column] != row["id"] or item[copies] < row["quantity"]]
    elif kind == "change-stock":
        row = find(after["stock"], payload["id"])
        edit = payload["edit"]
        field = edit["kind"]
        margins = {"marginLeft": "left", "marginRight": "right", "marginTop": "top", "marginBottom": "bottom"}
        allowed = {"label", "outline", "holes", "zones", "cost", "material", "thickness", "grainDegrees", "remnant"}
        require(field in allowed or field in margins)
        target = row["margin"] if field in margins else row
        name = margins.get(field, field)
        require(target.get(name) == edit["expected"], "mutation.conflict")
        if edit["replacement"] is None and field in {"label", "material", "thickness", "grainDegrees"}:
            target.pop(name, None)
        else:
            target[name] = copy.deepcopy(edit["replacement"])
        check_stock(row)
    elif kind in ("set-part-quantity", "set-stock-quantity"):
        part = kind == "set-part-quantity"
        name, column, copies = ("parts", "partId", "copy") if part else ("stock", "stockId", "stockCopy")
        row = find(after[name], payload["id"])
        require(row["quantity"] == payload["expected"], "mutation.conflict")
        target = payload["quantity"]
        require(target >= 0)
        pruned = [value for value in after["placements"] if value[column] == payload["id"] and value[copies] >= target]
        if payload.get("expectedPruned") is not None:
            require(sorted(pruned, key=key_of) == sorted(payload["expectedPruned"], key=key_of), "mutation.conflict")
        reserved = [value for value in after.get("waitingReservations", []) if part and value["partId"] == payload["id"] and value["copy"] >= target]
        if payload.get("expectedPrunedReservations") is not None:
            require(sorted(reserved, key=key_of) == sorted(payload["expectedPrunedReservations"], key=key_of), "mutation.conflict")
        restore = payload.get("restore", [])
        reservations = payload.get("restoreReservations", [])
        require(not (restore or reservations) or target > payload["expected"], "mutation.conflict")
        row["quantity"] = target
        (check_part if part else check_stock)(row)
        after["placements"] = [value for value in after["placements"] if value not in pruned]
        for value in restore:
            require(value[column] == payload["id"] and payload["expected"] <= value[copies] < target and all(key_of(item) != key_of(value) for item in after["placements"]), "mutation.conflict")
            check_placement(after, value)
            after["placements"] = upsert(after["placements"], copy.deepcopy(value), key_of)
        if part:
            existing = [value for value in after.get("waitingReservations", []) if value not in reserved]
            for value in reservations:
                require(value["partId"] == payload["id"] and payload["expected"] <= value["copy"] < target and all(key_of(item) != key_of(value) for item in existing + after["placements"]), "mutation.conflict")
                existing.append(copy.deepcopy(value))
            if existing or "waitingReservations" in after:
                after["waitingReservations"] = sorted(existing, key=key_of)
    elif kind == "resize-stock":
        row = find(after["stock"], payload["id"])
        require(row["outline"] == {"Rectangle": payload["expected"]}, "mutation.conflict")
        row["outline"] = {"Rectangle": copy.deepcopy(payload["rectangle"])}
        check_stock(row)
    elif kind == "change-placement":
        expected, replacement = payload.get("expected"), payload.get("replacement")
        require(expected is not None or replacement is not None, "mutation.conflict")
        key = key_of(expected or replacement)
        require(expected is None or key_of(expected) == key, "mutation.conflict")
        require(replacement is None or key_of(replacement) == key, "mutation.conflict")
        require(all(key_of(item) != key for item in after.get("waitingReservations", [])), "mutation.conflict")
        actual = next((item for item in after["placements"] if key_of(item) == key), None)
        require(actual == expected, "mutation.conflict")
        after["placements"] = [item for item in after["placements"] if key_of(item) != key]
        if replacement is not None:
            check_placement(after, replacement)
            after["placements"] = upsert(after["placements"], copy.deepcopy(replacement), key_of)
    elif kind == "change-linear":
        require(after["rules"].get("linear") == payload["expected"], "mutation.conflict")
        require(valid_linear(payload["replacement"]))
        after["rules"]["linear"] = copy.deepcopy(payload["replacement"])
    elif kind in ("begin-linear-result", "append-linear-result", "seal-linear-result", "clear-linear-stage", "truncate-linear-stage", "unseal-linear-result"):
        plan = after["rules"].get("linear")
        require(plan is not None and valid_linear(plan), "mutation.conflict")
        source = linear_source(plan)
        stage = after.get("linearStage")
        if kind == "begin-linear-result":
            previous = after.get("linearResult")
            require(stage is None and (previous is None or previous["runId"] != payload["runId"]) and payload["runId"] and payload["source"] == source and payload["placements"] + payload["unplaced"] == len(plan["elements"]), "mutation.conflict")
            after["linearStage"] = {"runId": payload["runId"], "source": source, "placementTotal": payload["placements"], "unplacedTotal": payload["unplaced"], "result": {"placements": [], "unplaced": []}}
        elif kind == "unseal-linear-result":
            result = after.get("linearResult")
            require(stage is None and result is not None and result["runId"] == payload["runId"] and result["source"] == payload["source"] == source and linear_result_id(result["result"]["placements"], result["result"]["unplaced"]) == payload["expectedResult"], "mutation.conflict")
            previous = payload.get("previous")
            if previous is not None:
                require(bool(previous["runId"]) and bool(previous["source"]) and (previous["source"] != source or linear_result_matches(plan, previous["result"])), "mutation.conflict")
            rows = result["result"]
            after["linearStage"] = {"runId": result["runId"], "source": result["source"], "placementTotal": len(rows["placements"]), "unplacedTotal": len(rows["unplaced"]), "result": rows}
            if previous is None: after.pop("linearResult", None)
            else: after["linearResult"] = copy.deepcopy(previous)
        else:
            require(stage is not None and stage["runId"] == payload["runId"] and stage["source"] == payload["source"], "mutation.conflict")
            rows = stage["result"]
            if kind == "clear-linear-stage":
                require(not rows["placements"] and not rows["unplaced"], "mutation.conflict")
                after.pop("linearStage")
            elif kind == "seal-linear-result":
                require(stage_matches(plan, stage) and len(rows["placements"]) == stage["placementTotal"] and len(rows["unplaced"]) == stage["unplacedTotal"] and linear_result_matches(plan, rows), "mutation.conflict")
                after["linearResult"] = {"runId": stage["runId"], "source": stage["source"], "result": copy.deepcopy(rows)}
                after.pop("linearStage")
            elif kind == "append-linear-result":
                batch, missing = payload["placements"], payload["unplaced"]
                require(stage_matches(plan, stage) and len(rows["placements"]) == payload["placementOffset"] and len(rows["unplaced"]) == payload["unplacedOffset"] and (batch or missing) and len(rows["placements"]) + len(batch) <= stage["placementTotal"] and len(rows["unplaced"]) + len(missing) <= stage["unplacedTotal"] and linear_batch(plan, len(rows["placements"]) + len(rows["unplaced"]), batch, missing), "mutation.conflict")
                rows["placements"].extend(copy.deepcopy(batch)); rows["unplaced"].extend(copy.deepcopy(missing))
            else:
                po, uo = payload["placementOffset"], payload["unplacedOffset"]
                require(stage_matches(plan, stage) and len(rows["placements"]) == payload["expectedPlacements"] and len(rows["unplaced"]) == payload["expectedUnplaced"] and po <= len(rows["placements"]) and uo <= len(rows["unplaced"]), "mutation.conflict")
                batch, missing = rows["placements"][po:], rows["unplaced"][uo:]
                require(linear_result_id(batch, missing) == payload["expectedTail"] and linear_batch(plan, po + uo, batch, missing), "mutation.conflict")
                del rows["placements"][po:]; del rows["unplaced"][uo:]
    elif kind == "change-rules":
        edit = payload["edit"]
        key = edit["kind"]
        require(after["rules"].get(key) == edit["expected"], "mutation.conflict")
        if edit["replacement"] is None:
            after["rules"].pop(key, None)
        else:
            after["rules"][key] = edit["replacement"]
        require(after["rules"]["spacing"] >= 0 and after["rules"]["kerf"] >= 0)
    elif kind == "move-placements":
        check_placements(after, payload["placements"])
        for row in payload["placements"]:
            after["placements"] = upsert(after["placements"], row, key_of)
    elif kind == "set-placements":
        check_placements(after, payload["placements"])
        after["placements"] = sorted(payload["placements"], key=key_of)
    elif kind in ("pin-placements", "unpin-placements"):
        placed(after, payload["keys"])
        wanted = {key_of(key) for key in payload["keys"]}
        for row in after["placements"]:
            if key_of(row) in wanted:
                row["pinned"] = kind == "pin-placements"
    elif kind == "unplace-placements":
        placed(after, payload["keys"])
        wanted = {key_of(key) for key in payload["keys"]}
        after["placements"] = [row for row in after["placements"] if key_of(row) not in wanted]
    else:
        check_document(payload["snapshot"])
        after = copy.deepcopy(payload["snapshot"])
    return after


def patch(before: dict, after: dict, plain: tuple, optional: tuple) -> dict:
    result = {name: after[name] if before[name] != after[name] else None for name in plain}
    if "margin" in result and result["margin"] is not None:
        result["margin"] = {side: value if before["margin"][side] != value else None for side, value in after["margin"].items()}
    if "margin" in result:
        result["contourEdits"] = []
    for name in optional:
        result[name] = {"value": after.get(name)} if before.get(name) != after.get(name) else None
    return result


def list_delta(before: list, after: list, key, plain: tuple, optional: tuple) -> dict:
    old = {key(row): row for row in before}
    new = {key(row): row for row in after}
    return {
        "removed": [{"id": key(row), "index": index} for index, row in enumerate(before) if key(row) not in new],
        "inserted": [{"index": index, "row": row} for index, row in enumerate(after) if key(row) not in old],
        "moved": [],
        "modified": [{"id": key(row), "patch": patch(old[key(row)], row, plain, optional)} for row in after if key(row) in old and old[key(row)] != row],
    }


def difference(before: dict, after: dict) -> dict:
    """🔺️ The sparse delta between two documents, every lane present."""
    delta = {
        "rules": patch(before["rules"], after["rules"], ("spacing", "kerf", "objective", "partInHole", "commonLine", "guillotine", "startCorner", "seed"), ("workLimit", "searchLanes", "curveTolerance", "linear")) if before["rules"] != after["rules"] else None,
        "parts": list_delta(before["parts"], after["parts"], lambda row: row["id"], PART_PATCH, PART_OPTIONAL),
        "stock": list_delta(before["stock"], after["stock"], lambda row: row["id"], STOCK_PATCH, STOCK_OPTIONAL),
        "placements": list_delta(before["placements"], after["placements"], key_text, PLACEMENT_PATCH, ()),
        "waitingReservations": list_delta(before.get("waitingReservations", []), after.get("waitingReservations", []), key_text, (), ()),
    }
    for key in ("linearResult", "linearStage"):
        if before.get(key) != after.get(key): delta[key] = {"value": after.get(key)}
    return delta


def apply(document: dict, mutation: dict) -> tuple:
    """▶️ `(after, diff, outcome)` of one mutation."""
    try:
        after = successor(document, mutation)
    except Refused as refusal:
        level = "error" if refusal.code == "mutation.target-missing" else "fatal"
        return document, difference(document, document), {"status": "rejected", "messages": [{"level": level, "code": refusal.code}]}
    if after == document:
        return document, difference(document, document), {"status": "applied", "messages": [{"level": "warning", "code": "mutation.no-op"}]}
    delta = difference(document, after)
    kind = kind_of(mutation)
    payload = mutation[variant(kind)]
    if kind in ("append-linear-result", "truncate-linear-stage"):
        delta.pop("linearStage", None)
        append = kind == "append-linear-result"
        delta["linearStageEdits"] = [{"runId": payload["runId"], "source": payload["source"], "placementOffset": payload["placementOffset"], "unplacedOffset": payload["unplacedOffset"], "removePlacements": 0 if append else payload["expectedPlacements"] - payload["placementOffset"], "removeUnplaced": 0 if append else payload["expectedUnplaced"] - payload["unplacedOffset"], "placements": payload["placements"] if append else [], "unplaced": payload["unplaced"] if append else []}]
    return after, delta, {"status": "applied"}


def inverse(document: dict, mutation: dict) -> list:
    """↩️ The exact inverse, listed in undo order (applied last first): it restores only the rows the mutation touched, except for whole-list replacement."""
    after, _, outcome = apply(document, mutation)
    if after == document:
        return []
    kind = kind_of(mutation)
    payload = mutation[variant(kind)]
    after_keys = {key_of(row): row for row in after["placements"]}
    dropped = [row for row in document["placements"] if key_of(row) not in after_keys]
    restore = [{"MovePlacements": {"placements": dropped}}] if dropped else []
    if kind == "create-part":
        return [{"DeletePart": {"id": payload["part"]["id"]}}]
    if kind == "create-stock":
        return [{"DeleteStock": {"id": payload["stock"]["id"]}}]
    if kind == "delete-part":
        return restore + [{"CreatePart": {"part": find(document["parts"], payload["id"])}}]
    if kind == "delete-stock":
        return restore + [{"CreateStock": {"stock": find(document["stock"], payload["id"])}}]
    if kind == "change-part":
        return restore + [{"ChangePart": {"part": find(document["parts"], payload["part"]["id"])}}]
    if kind == "change-stock":
        edit = payload["edit"]
        return [{"ChangeStock": {"id": payload["id"], "edit": {"kind": edit["kind"], "expected": edit["replacement"], "replacement": edit["expected"]}}}]
    if kind in ("set-part-quantity", "set-stock-quantity"):
        part = kind == "set-part-quantity"
        column, copies = ("partId", "copy") if part else ("stockId", "stockCopy")
        shrinking = payload["quantity"] < payload["expected"]
        body = {"id": payload["id"], "expected": payload["quantity"], "quantity": payload["expected"], "restore": [copy.deepcopy(row) for row in document["placements"] if shrinking and row[column] == payload["id"] and row[copies] >= payload["quantity"]]}
        if not shrinking:
            body["expectedPruned"] = sorted(payload.get("restore", []), key=key_of)
        if part:
            body["restoreReservations"] = [copy.deepcopy(row) for row in document.get("waitingReservations", []) if shrinking and row["partId"] == payload["id"] and row["copy"] >= payload["quantity"]]
            if not shrinking:
                body["expectedPrunedReservations"] = sorted(payload.get("restoreReservations", []), key=key_of)
        return [{variant(kind): body}]
    if kind == "resize-stock":
        return [{"ResizeStock": {"id": payload["id"], "expected": payload["rectangle"], "rectangle": payload["expected"]}}]
    if kind == "change-placement":
        return [{"ChangePlacement": {"expected": payload.get("replacement"), "replacement": payload.get("expected")}}]
    if kind == "change-linear":
        return [{"ChangeLinear": {"expected": payload["replacement"], "replacement": payload["expected"]}}]
    if kind in ("begin-linear-result", "append-linear-result", "seal-linear-result", "clear-linear-stage", "truncate-linear-stage", "unseal-linear-result"):
        identity = {"runId": payload["runId"], "source": payload["source"]}
        if kind == "begin-linear-result": return [{"ClearLinearStage": identity}]
        if kind == "clear-linear-stage":
            stage = document["linearStage"]
            return [{"BeginLinearResult": {**identity, "placements": stage["placementTotal"], "unplaced": stage["unplacedTotal"]}}]
        if kind == "append-linear-result":
            return [{"TruncateLinearStage": {**identity, "placementOffset": payload["placementOffset"], "unplacedOffset": payload["unplacedOffset"], "expectedPlacements": payload["placementOffset"] + len(payload["placements"]), "expectedUnplaced": payload["unplacedOffset"] + len(payload["unplaced"]), "expectedTail": linear_result_id(payload["placements"], payload["unplaced"])}}]
        if kind == "truncate-linear-stage":
            result = document["linearStage"]["result"]
            return [{"AppendLinearResult": {**identity, "placementOffset": payload["placementOffset"], "unplacedOffset": payload["unplacedOffset"], "placements": result["placements"][payload["placementOffset"]:], "unplaced": result["unplaced"][payload["unplacedOffset"]:]}}]
        if kind == "seal-linear-result":
            result = document["linearStage"]["result"]
            return [{"UnsealLinearResult": {**identity, "previous": document.get("linearResult"), "expectedResult": linear_result_id(result["placements"], result["unplaced"])}}]
        return [{"SealLinearResult": identity}]
    if kind == "change-rules":
        return [{"ChangeRules": {"edit": {"kind": payload["edit"]["kind"], "expected": payload["edit"]["replacement"], "replacement": payload["edit"]["expected"]}}}]
    if kind == "set-placements":
        return [{"SetPlacements": {"placements": document["placements"]}}]
    if kind == "replace-content":
        return [{"ReplaceContent": {"snapshot": document}}]
    before_keys = {key_of(row): row for row in document["placements"]}
    if kind == "move-placements":
        old = [before_keys[key_of(row)] for row in payload["placements"] if key_of(row) in before_keys and before_keys[key_of(row)] != row]
        new = [{"partId": row["partId"], "copy": row["copy"]} for row in payload["placements"] if key_of(row) not in before_keys]
        return ([{"MovePlacements": {"placements": old}}] if old else []) + ([{"UnplacePlacements": {"keys": new}}] if new else [])
    if kind == "unplace-placements":
        return restore
    changed = [key for key in payload["keys"] if before_keys[key_of(key)]["pinned"] != (kind == "pin-placements")]
    return [{"UnpinPlacements" if kind == "pin-placements" else "PinPlacements": {"keys": changed}}]


def replay(root: pathlib.Path) -> int:
    """🔁️ Checks every committed vector and reports all discrepancies."""
    count = 0
    failures = []
    for case in sorted(root.glob("*/*")):
        def read(*parts):
            return json.loads(case.joinpath(*parts, "🔣️.json").read_text(encoding="utf-8"))
        try:
            before = read("📸️snapshot", "⬅️before")
            mutation = read("🦠️mutation")
            after, diff, outcome = apply(before, mutation)
            for name, got, want in (("after", after, read("📸️snapshot", "➡️after")), ("diff", diff, read("🔺️diff")), ("outcome", outcome, read("🎯️outcome"))):
                if got != want:
                    failures.append("%s: %s differs" % (case, name))
            current = after
            for step in reversed(inverse(before, mutation)):
                current, _, result = apply(current, step)
                if result["status"] != "applied":
                    raise ValueError("inverse was refused: %s" % result)
            if current != before:
                failures.append("%s: inverse differs" % case)
            count += 1
        except Exception as error:
            failures.append("%s: %s: %s" % (case, type(error).__name__, error))
    if failures:
        for failure in failures:
            print(failure, file=sys.stderr)
        raise SystemExit("%d discrepancies; %d vectors checked" % (len(failures), count))
    return count


if __name__ == "__main__":
    print("replayed %d vectors" % replay(pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures" / "🧬️mutations"))
