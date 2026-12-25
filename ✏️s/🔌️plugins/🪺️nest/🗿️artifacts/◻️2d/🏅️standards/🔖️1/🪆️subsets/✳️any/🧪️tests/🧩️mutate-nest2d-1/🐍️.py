#!/usr/bin/env python3
"""🪺️ An independent Python second implementation of the `s.nest.nest2d` document and its thirteen mutations.

It is written from the frozen schema table, never from the Rust sources. Run it directly to replay every committed
vector below `🧫️fixtures/🧬️mutations`; it exits non-zero on the first divergence.
"""

from __future__ import annotations

import copy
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
    elif kind in ("change-part", "change-stock"):
        noun, name, check, column, copies = ("part", "parts", check_part, "partId", "copy") if kind == "change-part" else ("stock", "stock", check_stock, "stockId", "stockCopy")
        row = payload[noun]
        find(after[name], row["id"])
        check(row)
        after[name] = upsert(after[name], row, lambda item: item["id"])
        after["placements"] = [item for item in after["placements"] if item[column] != row["id"] or item[copies] < row["quantity"]]
    elif kind == "change-rules":
        require(payload["rules"]["spacing"] >= 0 and payload["rules"]["kerf"] >= 0)
        after["rules"] = payload["rules"]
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
    return {
        "rules": after["rules"] if before["rules"] != after["rules"] else None,
        "parts": list_delta(before["parts"], after["parts"], lambda row: row["id"], PART_PATCH, PART_OPTIONAL),
        "stock": list_delta(before["stock"], after["stock"], lambda row: row["id"], STOCK_PATCH, STOCK_OPTIONAL),
        "placements": list_delta(before["placements"], after["placements"], key_text, PLACEMENT_PATCH, ()),
    }


def apply(document: dict, mutation: dict) -> tuple:
    """▶️ `(after, diff, outcome)` of one mutation."""
    try:
        after = successor(document, mutation)
    except Refused as refusal:
        level = "error" if refusal.code == "mutation.target-missing" else "fatal"
        return document, difference(document, document), {"status": "rejected", "messages": [{"level": level, "code": refusal.code}]}
    if after == document:
        return document, difference(document, document), {"status": "applied", "messages": [{"level": "warning", "code": "mutation.no-op"}]}
    return after, difference(document, after), {"status": "applied"}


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
        return restore + [{"ChangeStock": {"stock": find(document["stock"], payload["stock"]["id"])}}]
    if kind == "change-rules":
        return [{"ChangeRules": {"rules": document["rules"]}}]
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
    """🔁️ Replays every committed vector and returns the number checked."""
    count = 0
    for case in sorted(root.glob("*/*")):
        def read(*parts, case=case):
            return json.loads(case.joinpath(*parts, "🔣️.json").read_text(encoding="utf-8"))

        before = read("📸️snapshot", "⬅️before")
        mutation = read("🦠️mutation")
        after, diff, outcome = apply(before, mutation)
        for name, got, want in (("after", after, read("📸️snapshot", "➡️after")), ("diff", diff, read("🔺️diff")), ("outcome", outcome, read("🎯️outcome"))):
            if got != want:
                sys.exit("%s differs in %s" % (name, case))
        current = after
        for step in reversed(inverse(before, mutation)):
            current, _, _ = apply(current, step)
        if current != before:
            sys.exit("inverse differs in %s" % case)
        count += 1
    return count


if __name__ == "__main__":
    print("replayed %d vectors" % replay(pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures" / "🧬️mutations"))
