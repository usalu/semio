#!/usr/bin/env python3
"""🀄️ An INDEPENDENT second implementation of the `s.wfc.wfc2d` document and its twenty-five typed
mutations, in Python, serving as this case's differential oracle.

**Why a second implementation and not a third-party library.** A `wfc2d` document is the INPUT to a
wave-function-collapse solve, not its output: free-placed rectangular slots, an explicit adjacency
edge list with NAMED relation classes, a tile alphabet carrying its own inline 2D media, and a rule
set, all under one `seed`. A WFC library computes a collapse; none of them carries the problem
statement as a document, and none of them reads this carrier. That this algebra is adjudicable by a
Python twin was settled by `mutate-assembly-1`, this artifact's direct ancestor, over the same
carrier shape.

**What it was written from.**

* `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json` — the seven members of the snapshot.
* `…/🧬️schema/🧬️mutations/🔣️.json` — the twenty-five externally tagged payload shapes.
* the twenty-one committed `(before, mutation, diff, outcome, after)` quintets, for the verbs, their
  argument lists, and the four things only they state: that this subset tags its mutations
  EXTERNALLY (`{"CreateSlot": {…}}`, a PascalCase variant name as the single key); that every create
  inserts at the CANONICAL ASCENDING-`id` position rather than at the end, which is what makes a
  create/delete pair point-invertible; that `delete-slot` cascades into the edges naming the slot and
  `delete-tile` cascades into the rules naming the tile, the slot pins holding it and the slot
  restrictions allowing it, each saying so with one `info`-level `mutation.cascade`; and that a diff is TOTAL — every lane is an
  explicit key, an untouched one carrying `null` or `[]`, never an omitted key.

**No Rust was read to write this.** Run it directly (`python3 🐍️.py`) to replay every committed
quintet under this subset's `🧫️fixtures/🧬️mutations/` tree; it exits non-zero on the first divergence.
"""

# region 🔖️Imports
from __future__ import annotations

import base64
import copy
import hashlib
import itertools
import json
import math
import pathlib
import re
import sys

# endregion 🔖️Imports


# region 🔖️Vocabulary
MEMBERS = ("schema", "seed", "solver", "slots", "edges", "tiles", "rules")
"""🗂️ The members the snapshot declares — and the cross-language projection."""

KINDS = (
    "change-seed",
    "create-slot",
    "delete-slot",
    "move-slot",
    "resize-slot",
    "connect-slots",
    "disconnect-slots",
    "pin-slot",
    "unpin-slot",
    "create-tile",
    "delete-tile",
    "change-tile-weight",
    "change-tile-media",
    "create-rule",
    "delete-rule",
    "drag-slots",
    "set-slot-positions",
    "change-tile-label",
    "change-rule",
    "change-edge-relation",
    "change-solver",
    "restrict-slot",
    "set-slot-pins",
    "replace-content",
    "set-slot-restrictions",
)
"""🏷️ Every kind the catalog declares, in its declared order — also the binary tag order."""

COLLECTIONS = {"slots": "slots", "edges": "edges", "tiles": "tiles", "rules": "rules"}
"""🗃️ The four ordered id-keyed collections, each with its own removed/added/patched diff rows."""

PATCH_FIELDS = {
    "slots": (("x", False), ("y", False), ("width", False), ("height", False), ("pinnedTileId", True), ("allowedTileIds", False)),
    "edges": (("fromSlotId", False), ("toSlotId", False), ("relation", False)),
    "tiles": (("weight", False), ("media", False), ("label", True)),
    "rules": (("tileAId", False), ("tileBId", False), ("allowed", False), ("relation", True)),
}
"""🩹 Per collection, the fields a row patch may set, in wire order; `True` marks an optional field wrapped as `{"value": …}`."""


def rows(removed=None, added=None, patched=None):
    """📂 One collection's delta: removed ids, added rows (landing at their canonical position) and per-row patches."""
    return {"removed": removed or [], "added": added or [], "patched": patched or []}


EMPTY_DIFF = {"schema": None, "seed": None, "solver": None, "slots": rows(), "edges": rows(), "tiles": rows(), "rules": rows()}
"""🔺️ A diff is TOTAL: every lane is present, an untouched one empty."""


def patch(collection, identifier, **fields):
    """🩹 One row patch: every field present, the unset ones `None`, optional fields wrapped."""
    body = {}
    for name, optional in PATCH_FIELDS[collection]:
        if name in fields:
            body[name] = {"value": fields[name]} if optional else fields[name]
        else:
            body[name] = None
    return {"id": identifier, "patch": body}
# endregion 🔖️Vocabulary


# region 🔖️Algebra
def ordered_index(rows, identifier):
    """🔢 The position `identifier` occupies in an ascending-`id` collection."""
    for index, row in enumerate(rows):
        if row["id"] > identifier:
            return index
    return len(rows)


def diff_of(**lanes):
    """🔺️ One total diff with the named lanes filled in."""
    row = copy.deepcopy(EMPTY_DIFF)
    row.update(lanes)
    return row


def refuse(level, code):
    return diff_of(), [{"level": level, "code": code}]


def noop():
    return diff_of(), [{"level": "warning", "code": "mutation.no-op"}]


def listed_outcome(diff, skipped, released=False):
    """⏭️ The outcome of a slot edit: what it changes, a notice for a released pin and one for skipped targets."""
    messages = [{"level": "info", "code": "mutation.cascade"}] if released else []
    messages += [{"level": "warning", "code": "mutation.partial"}] if skipped else []
    if diff is None:
        return (diff_of(), messages) if skipped else noop()
    return diff, messages


def find(rows, identifier):
    for index, row in enumerate(rows):
        if row["id"] == identifier:
            return index, row
    return -1, None


def strip_pin(slot):
    row = dict(slot)
    row.pop("pinnedTileId", None)
    return row


def distinct(identifiers):
    """🛂️ At least one id, and none twice."""
    return len(identifiers) > 0 and len(set(identifiers)) == len(identifiers)


def canonical(identifiers):
    """🧮️ The canonical form of an allowed tile list: ascending and unique."""
    return sorted(set(identifiers))


def solver_refused(solver):
    """🛂️ The solver settings invariant: a positive attempt count and restart parameters that match the schedule."""
    kind, base, factor = solver["restart"]["kind"], solver["restart"].get("base"), solver["restart"].get("factor")
    if solver["maxAttempts"] < 1 or (base is not None and base < 1):
        return True
    if kind == "never":
        return base is not None or factor is not None
    if kind == "geometric":
        return base is None or factor is None or not factor > 1
    return base is None or factor is not None


def finite(*values):
    return all(isinstance(value, (int, float)) and math.isfinite(value) for value in values)


def partial(missing):
    """⚠️ The `mutation.partial` warning a multi-slot leaf raises for slots the document lacks."""
    return [{"level": "warning", "code": "mutation.partial"}] if missing else []


def content_of(document):
    """📦️ Everything a document holds besides its schema."""
    return {member: document[member] for member in MEMBERS if member != "schema"}


def content_broken(content):
    """🚧️ Whether replacement content breaks an invariant of the document."""
    for member in COLLECTIONS:
        ids = [row["id"] for row in content[member]]
        if any(left >= right for left, right in zip(ids, ids[1:])):
            return True
    tiles = {tile["id"] for tile in content["tiles"]}
    slots = {slot["id"] for slot in content["slots"]}
    for slot in content["slots"]:
        allowed = slot.get("allowedTileIds", [])
        named = allowed + ([slot["pinnedTileId"]] if slot.get("pinnedTileId") is not None else [])
        if min(slot["width"], slot["height"]) <= 0 or allowed != sorted(set(allowed)) or not set(named) <= tiles:
            return True
    return (
        solver_refused(content["solver"])
        or len(tiles) > 0xFFFE
        or any(tile["weight"] < 0 for tile in content["tiles"])
        or any(not edge["relation"] or not {edge["fromSlotId"], edge["toSlotId"]} <= slots for edge in content["edges"])
        or any(not {rule["tileAId"], rule["tileBId"]} <= tiles for rule in content["rules"])
    )


def legacy_mutate(document, mutation):
    """🔺️ The dispatch in the keyed-rows vocabulary (removed ids, added rows, patches): `(diff, messages)` for one externally tagged mutation."""
    [(variant, payload)] = mutation.items()
    if variant == "DragSlots":
        targets = payload["targets"]
        if not distinct(targets) or not finite(payload["dx"], payload["dy"]):
            return refuse("fatal", "mutation.invariant")
        missing = [identifier for identifier in targets if find(document["slots"], identifier)[0] == -1]
        if len(missing) == len(targets):
            return refuse("error", "mutation.target-missing")
        if payload["dx"] == 0 and payload["dy"] == 0:
            return diff_of(), partial(missing) + [{"level": "warning", "code": "mutation.no-op"}]
        moved = [patch("slots", slot["id"], x=slot["x"] + payload["dx"], y=slot["y"] + payload["dy"]) for slot in document["slots"] if slot["id"] in targets]
        return diff_of(slots=rows(patched=moved)), partial(missing)
    if variant == "SetSlotPositions":
        positions = payload["positions"]
        identifiers = [position["id"] for position in positions]
        if not distinct(identifiers) or not all(finite(position["x"], position["y"]) for position in positions):
            return refuse("fatal", "mutation.invariant")
        missing = [identifier for identifier in identifiers if find(document["slots"], identifier)[0] == -1]
        if len(missing) == len(identifiers):
            return refuse("error", "mutation.target-missing")
        moved = []
        for slot in document["slots"]:
            position = next((row for row in positions if row["id"] == slot["id"]), None)
            if position is not None and (position["x"], position["y"]) != (slot["x"], slot["y"]):
                moved.append(patch("slots", slot["id"], x=position["x"], y=position["y"]))
        if not moved:
            return diff_of(), partial(missing) + [{"level": "warning", "code": "mutation.no-op"}]
        return diff_of(slots=rows(patched=moved)), partial(missing)
    if variant == "ChangeSolver":
        solver = payload["solver"]
        if solver_refused(solver):
            return refuse("fatal", "mutation.invariant")
        return noop() if document["solver"] == solver else (diff_of(solver=solver), [])
    if variant == "ChangeSeed":
        return noop() if document["seed"] == payload["seed"] else (diff_of(seed=payload["seed"]), [])
    if variant == "CreateSlot":
        slot = payload["slot"]
        if find(document["slots"], slot["id"])[0] != -1:
            return refuse("fatal", "mutation.duplicate-id")
        if slot["width"] <= 0 or slot["height"] <= 0:
            return refuse("fatal", "mutation.invariant")
        if "pinnedTileId" in slot and find(document["tiles"], slot["pinnedTileId"])[0] == -1:
            return refuse("fatal", "mutation.invariant")
        allowed = canonical(slot.get("allowedTileIds", []))
        if any(find(document["tiles"], tile_id)[0] == -1 for tile_id in allowed):
            return refuse("fatal", "mutation.invariant")
        added = {name: value for name, value in slot.items() if name != "allowedTileIds"}
        return diff_of(slots=rows(added=[{**added, **({"allowedTileIds": allowed} if allowed else {})}])), []
    if variant == "DeleteSlot":
        identifier = payload["id"]
        if find(document["slots"], identifier)[0] == -1:
            return refuse("error", "mutation.target-missing")
        incident = [edge["id"] for edge in document["edges"] if identifier in (edge["fromSlotId"], edge["toSlotId"])]
        messages = [] if not incident else [{"level": "info", "code": "mutation.cascade"}]
        return diff_of(slots=rows(removed=[identifier]), edges=rows(removed=incident)), messages
    if variant == "MoveSlot":
        index, slot = find(document["slots"], payload["id"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        if slot["x"] == payload["x"] and slot["y"] == payload["y"]:
            return noop()
        return diff_of(slots=rows(patched=[patch("slots", slot["id"], x=payload["x"], y=payload["y"])])), []
    if variant == "ResizeSlot":
        index, slot = find(document["slots"], payload["id"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        if payload["width"] <= 0 or payload["height"] <= 0:
            return refuse("fatal", "mutation.invariant")
        if slot["width"] == payload["width"] and slot["height"] == payload["height"]:
            return noop()
        return diff_of(slots=rows(patched=[patch("slots", slot["id"], width=payload["width"], height=payload["height"])])), []
    if variant == "ConnectSlots":
        edge = payload["edge"]
        if find(document["edges"], edge["id"])[0] != -1:
            return refuse("fatal", "mutation.duplicate-id")
        for endpoint in (edge["fromSlotId"], edge["toSlotId"]):
            if find(document["slots"], endpoint)[0] == -1:
                return refuse("fatal", "mutation.invariant")
        if not edge["relation"]:
            return refuse("fatal", "mutation.invariant")
        return diff_of(edges=rows(added=[edge])), []
    if variant == "DisconnectSlots":
        if find(document["edges"], payload["id"])[0] == -1:
            return refuse("error", "mutation.target-missing")
        return diff_of(edges=rows(removed=[payload["id"]])), []
    if variant == "PinSlot":
        index, slot = find(document["slots"], payload["id"])
        if index == -1:
            return listed_outcome(None, 1)
        if find(document["tiles"], payload["tileId"])[0] == -1:
            return listed_outcome(None, 1)
        if slot.get("pinnedTileId") == payload["tileId"]:
            return noop()
        if not pinnable(document, slot, payload["tileId"]):
            return listed_outcome(None, 1)
        return diff_of(slots=rows(patched=[patch("slots", slot["id"], pinnedTileId=payload["tileId"])])), []
    if variant == "RestrictSlot":
        index, slot = find(document["slots"], payload["id"])
        if index == -1:
            return listed_outcome(None, 1)
        allowed = canonical(payload["tileIds"])
        if any(find(document["tiles"], tile_id)[0] == -1 for tile_id in allowed):
            return listed_outcome(None, 1)
        if slot.get("allowedTileIds", []) == allowed:
            return noop()
        released = releases(slot, allowed)
        change = patch("slots", slot["id"], allowedTileIds=allowed, **({"pinnedTileId": None} if released else {}))
        return listed_outcome(diff_of(slots=rows(patched=[change])), 0, released)
    if variant == "UnpinSlot":
        index, slot = find(document["slots"], payload["id"])
        if index == -1:
            return listed_outcome(None, 1)
        if "pinnedTileId" not in slot:
            return noop()
        return diff_of(slots=rows(patched=[patch("slots", slot["id"], pinnedTileId=None)])), []
    if variant == "CreateTile":
        tile = payload["tile"]
        if find(document["tiles"], tile["id"])[0] != -1:
            return refuse("fatal", "mutation.duplicate-id")
        if tile["weight"] < 0:
            return refuse("fatal", "mutation.invariant")
        return diff_of(tiles=rows(added=[tile])), []
    if variant == "DeleteTile":
        identifier = payload["id"]
        if find(document["tiles"], identifier)[0] == -1:
            return refuse("error", "mutation.target-missing")
        orphaned = [rule["id"] for rule in document["rules"] if identifier in (rule["tileAId"], rule["tileBId"])]
        released = []
        for slot in document["slots"]:
            fields = {}
            if slot.get("pinnedTileId") == identifier:
                fields["pinnedTileId"] = None
            if identifier in slot.get("allowedTileIds", []):
                fields["allowedTileIds"] = [tile_id for tile_id in slot["allowedTileIds"] if tile_id != identifier]
            if fields:
                released.append(patch("slots", slot["id"], **fields))
        messages = [] if not orphaned and not released else [{"level": "info", "code": "mutation.cascade"}]
        return diff_of(tiles=rows(removed=[identifier]), rules=rows(removed=orphaned), slots=rows(patched=released)), messages
    if variant == "ReplaceContent":
        content = payload["content"]
        if content_broken(content):
            return refuse("error", "mutation.invariant")
        held = content_of(document)
        if held == content:
            return noop()
        delta = diff_of(**{member: rows(removed=[row["id"] for row in document[member]], added=content[member]) for member in COLLECTIONS})
        for member in ("seed", "solver"):
            if held[member] != content[member]:
                delta[member] = content[member]
        return delta, []
    if variant == "SetSlotRestrictions":
        listed = listed_restrictions(document, payload)
        if listed == "layout":
            return listed_outcome(None, 1)
        if listed is None:
            return refuse("fatal", "mutation.invariant")
        present = [slot for slot in document["slots"] if slot["id"] in listed and known_tiles(document, listed[slot["id"]])]
        moved = [slot for slot in present if slot.get("allowedTileIds", []) != listed[slot["id"]]]
        narrowed = [patch("slots", slot["id"], allowedTileIds=listed[slot["id"]], **({"pinnedTileId": None} if releases(slot, listed[slot["id"]]) else {})) for slot in moved]
        return listed_outcome(diff_of(slots=rows(patched=narrowed)) if narrowed else None, len(listed) - len(present), any(releases(slot, listed[slot["id"]]) for slot in moved))
    if variant == "SetSlotPins":
        listed = listed_pins(document, payload)
        if listed == "layout":
            return listed_outcome(None, 1)
        if listed is None:
            return refuse("fatal", "mutation.invariant")
        present = [slot for slot in document["slots"] if slot["id"] in listed and pinnable(document, slot, listed[slot["id"]])]
        pinned = [patch("slots", slot["id"], pinnedTileId=listed[slot["id"]]) for slot in present if slot.get("pinnedTileId") != listed[slot["id"]]]
        return listed_outcome(diff_of(slots=rows(patched=pinned)) if pinned else None, len(listed) - len(present))
    if variant == "ChangeTileWeight":
        index, tile = find(document["tiles"], payload["tileId"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        if payload["weight"] < 0:
            return refuse("fatal", "mutation.invariant")
        if tile["weight"] == payload["weight"]:
            return noop()
        return diff_of(tiles=rows(patched=[patch("tiles", tile["id"], weight=payload["weight"])])), []
    if variant == "ChangeTileMedia":
        index, tile = find(document["tiles"], payload["tileId"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        if tile.get("media") == payload["media"]:
            return noop()
        return diff_of(tiles=rows(patched=[patch("tiles", tile["id"], media=payload["media"])])), []
    if variant == "ChangeTileLabel":
        index, tile = find(document["tiles"], payload["tileId"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        label = payload.get("label")
        if label is not None and not label.strip():
            return refuse("fatal", "mutation.invariant")
        if tile.get("label") == label:
            return noop()
        return diff_of(tiles=rows(patched=[patch("tiles", tile["id"], label=label)])), []
    if variant == "ChangeRule":
        index, rule = find(document["rules"], payload["id"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        if any(find(document["tiles"], payload[key])[0] == -1 for key in ("tileAId", "tileBId")):
            return refuse("fatal", "mutation.invariant")
        relation = payload.get("relation")
        if relation is not None and not relation.strip():
            return refuse("fatal", "mutation.invariant")
        changed = {}
        for key in ("tileAId", "tileBId", "allowed"):
            if rule[key] != payload[key]:
                changed[key] = payload[key]
        if rule.get("relation") != relation:
            changed["relation"] = relation
        if not changed:
            return noop()
        return diff_of(rules=rows(patched=[patch("rules", rule["id"], **changed)])), []
    if variant == "ChangeEdgeRelation":
        index, edge = find(document["edges"], payload["id"])
        if index == -1:
            return refuse("error", "mutation.target-missing")
        if not payload["relation"].strip():
            return refuse("fatal", "mutation.invariant")
        declared = {e["relation"] for e in document["edges"]} | {r["relation"] for r in document["rules"] if r.get("relation") is not None} | {"adjacent"}
        if payload["relation"] not in declared:
            return refuse("fatal", "mutation.invariant")
        if edge["relation"] == payload["relation"]:
            return noop()
        return diff_of(edges=rows(patched=[patch("edges", edge["id"], relation=payload["relation"])])), []
    if variant == "CreateRule":
        rule = payload["rule"]
        if find(document["rules"], rule["id"])[0] != -1:
            return refuse("fatal", "mutation.duplicate-id")
        for tile_id in (rule["tileAId"], rule["tileBId"]):
            if find(document["tiles"], tile_id)[0] == -1:
                return refuse("fatal", "mutation.invariant")
        return diff_of(rules=rows(added=[rule])), []
    if variant == "DeleteRule":
        if find(document["rules"], payload["id"])[0] == -1:
            return refuse("error", "mutation.target-missing")
        return diff_of(rules=rows(removed=[payload["id"]])), []
    raise AssertionError(f"unknown wfc2d mutation variant {variant!r}")


def positional(document, legacy):
    """📍 The keyed-rows diff as positional list deltas: removals at their base index, insertions at their canonical after index."""
    out = dict(legacy)
    for member in COLLECTIONS:
        base, rows_ = document[member], legacy[member]
        removed = [{"id": identifier, "index": next(at for at, row in enumerate(base) if row["id"] == identifier)} for identifier in rows_["removed"] if any(row["id"] == identifier for row in base)]
        gone = {entry["id"] for entry in removed}
        running = [row for row in base if row["id"] not in gone]
        for row in rows_["added"]:
            running.insert(ordered_index(running, row["id"]), row)
        inserted = [{"index": next(at for at, existing in enumerate(running) if existing["id"] == row["id"]), "row": row} for row in rows_["added"]]
        out[member] = {"removed": removed, "inserted": inserted, "moved": [], "modified": rows_["patched"]}
    return out


def mutate(document, mutation):
    """🔺️ The whole dispatch: `(diff, messages)` for one externally tagged mutation, rows as positional list deltas."""
    legacy, messages = legacy_mutate(document, mutation)
    return positional(document, legacy), messages


def apply_collection(base, delta, collection):
    """📂 The positional list-delta apply: removed and moved ids are checked at their base index, inserted and moved rows take their after slots, survivors fill the rest in base order, then the patches write."""
    taken = set()
    for entry in delta["removed"] + [{"id": move["id"], "index": move["from"]} for move in delta["moved"]]:
        if entry["index"] >= len(base) or base[entry["index"]]["id"] != entry["id"] or entry["index"] in taken:
            raise AssertionError(f"{entry['id']!r} is not at base index {entry['index']}")
        taken.add(entry["index"])
    slots = [None] * (len(base) - len(delta["removed"]) + len(delta["inserted"]))
    for entry in delta["inserted"]:
        if entry["index"] >= len(slots) or slots[entry["index"]] is not None:
            raise AssertionError(f"inserted {entry['row']['id']!r} has no free after slot {entry['index']}")
        slots[entry["index"]] = entry["row"]
    for move in delta["moved"]:
        slots[move["to"]] = base[move["from"]]
    survivors = iter([row for at, row in enumerate(base) if at not in taken])
    result = [slot if slot is not None else next(survivors) for slot in slots]
    if len({row["id"] for row in result}) != len(result):
        raise AssertionError("two rows of the after list carry the same id")
    optional = {name for name, wrapped in PATCH_FIELDS[collection] if wrapped}
    for entry in delta["modified"]:
        at = next((position for position, row in enumerate(result) if row["id"] == entry["id"]), -1)
        if at == -1:
            raise AssertionError(f"modified {entry['id']!r} does not exist")
        row = dict(result[at])
        for name, value in entry["patch"].items():
            if value is None:
                continue
            if name in optional:
                if value["value"] is None:
                    row.pop(name, None)
                else:
                    row[name] = value["value"]
            elif name == "allowedTileIds" and not value:
                row.pop(name, None)
            else:
                row[name] = value
        result[at] = row
    return result


def packed_words(packed):
    """🔢️ The little-endian u16 words of a packed string."""
    raw = base64.b64decode(packed, validate=True)
    return [int.from_bytes(raw[at : at + 2], "little") for at in range(0, len(raw) - 1, 2)]


def pack_words(words):
    """🗜️ The packed form of u16 words."""
    return base64.b64encode(b"".join(word.to_bytes(2, "little") for word in words)).decode()


def known_tiles(document, identifiers):
    """🧱️ Whether the document has every one of these tiles."""
    return set(identifiers) <= {tile["id"] for tile in document["tiles"]}


def pinnable(document, slot, tile):
    """📌️ Whether a slot can take this pin: releasing always, a tile only when it exists and no restriction excludes it."""
    return tile is None or (known_tiles(document, [tile]) and (not slot.get("allowedTileIds") or tile in slot["allowedTileIds"]))


def layout_digest(document):
    """🪪️ SHA-256 over the length-prefixed slot ids, four 0xFF bytes and the length-prefixed tile ids."""
    listed = lambda entries: b"".join(len(entry["id"].encode()).to_bytes(4, "little") + entry["id"].encode() for entry in entries)
    return hashlib.sha256(listed(document["slots"]) + b"\xff" * 4 + listed(document["tiles"])).hexdigest()


def named_by_id(names):
    """🏷️ Whether an operation still names its slots by id: each name's bytes plus 7 stay within three quarters of a sync message."""
    return sum(len(name.encode()) + 7 for name in names) <= 196608


def named(document, payload, packed, keep):
    """🪜️ The changed slots and their words, by id or by position against an unchanged layout; "layout" or nothing otherwise."""
    slots, layout = payload["slots"], payload["layout"]
    if layout:
        if slots:
            return None
        if layout != layout_digest(document):
            return "layout"
        slots = [slot["id"] for slot in document["slots"]]
    words = packed_words(packed)
    if len(words) != len(slots):
        return None
    pairs = [(slot, word) for slot, word in zip(slots, words) if not layout or word != keep]
    return pairs if len({slot for slot, _ in pairs}) == len(pairs) else None


def listed_pins(document, payload):
    """🔓️ The pin of every slot the payload changes."""
    pairs, tiles = named(document, payload, payload["pins"], 0xFFFE), payload["tiles"]
    if pairs is None or pairs == "layout":
        return pairs
    if any(word != 0xFFFF and word >= len(tiles) for _, word in pairs):
        return None
    return {slot: None if word == 0xFFFF else tiles[word] for slot, word in pairs}


def listed_restrictions(document, payload):
    """🔓️ The canonical tile list of every slot the payload changes."""
    pairs = named(document, payload, payload["restrictions"], 0xFFFF)
    if pairs is None or pairs == "layout":
        return pairs
    tiles, flat, sets, at = payload["tiles"], packed_words(payload["tileSets"]), [], 0
    while at < len(flat):
        chosen = flat[at + 1 : at + 1 + flat[at]]
        if len(chosen) != flat[at] or any(word >= len(tiles) for word in chosen):
            return None
        sets.append(sorted({tiles[word] for word in chosen}))
        at += 1 + flat[at]
    if any(word >= len(sets) for _, word in pairs):
        return None
    return {slot: sets[word] for slot, word in pairs}


def releases(slot, allowed):
    """✂️ Whether a new restriction releases the slot's pin."""
    return bool(allowed) and slot.get("pinnedTileId") is not None and slot["pinnedTileId"] not in allowed


def pinning(document, changes):
    """🧲️ One operation that gives every listed slot, given by its position, its listed pin; nothing for an empty list."""
    if not changes:
        return []
    tiles = list(dict.fromkeys(tile for _, tile in changes if tile is not None))
    words = [0xFFFF if tile is None else tiles.index(tile) for _, tile in changes]
    slots, layout = [document["slots"][at]["id"] for at, _ in changes], ""
    if not named_by_id(slots + tiles):
        every = [0xFFFE] * len(document["slots"])
        for (at, _), word in zip(changes, words):
            every[at] = word
        slots, words, layout = [], every, layout_digest(document)
    return [{"SetSlotPins": {"slots": slots, "tiles": tiles, "pins": pack_words(words), "layout": layout}}]


def restricting(document, changes):
    """🧱️ One operation that gives every listed slot, given by its position, its listed tile list; nothing for an empty list."""
    if not changes:
        return []
    tiles, palette, sets, words = [], [], [], []
    for _, allowed in changes:
        if allowed not in palette:
            palette.append(allowed)
            tiles += [tile for tile in allowed if tile not in tiles]
            sets += [len(allowed), *(tiles.index(tile) for tile in allowed)]
        words.append(palette.index(allowed))
    slots, layout = [document["slots"][at]["id"] for at, _ in changes], ""
    if not named_by_id(slots + tiles):
        every = [0xFFFF] * len(document["slots"])
        for (at, _), word in zip(changes, words):
            every[at] = word
        slots, words, layout = [], every, layout_digest(document)
    return [{"SetSlotRestrictions": {"slots": slots, "tiles": tiles, "tileSets": pack_words(sets), "restrictions": pack_words(words), "layout": layout}}]


def apply_diff(document, diff):
    """🩹 Applies a total diff — the Rust `MutationDiff::apply` twin."""
    result = copy.deepcopy(document)
    if diff["schema"] is not None:
        result["schema"] = diff["schema"]
    if diff["seed"] is not None:
        result["seed"] = diff["seed"]
    if diff["solver"] is not None:
        result["solver"] = diff["solver"]
    for member in COLLECTIONS:
        result[member] = apply_collection(result[member], diff[member], member)
    return result


def inverse(document, mutation):
    """↩️ The inverse steps, mirroring each `↩️inverse/🦀️.rs` leaf exactly."""
    [(variant, payload)] = mutation.items()
    if variant == "DragSlots":
        if not distinct(payload["targets"]) or not finite(payload["dx"], payload["dy"]) or (payload["dx"], payload["dy"]) == (0, 0):
            return []
        positions = [{"id": slot["id"], "x": slot["x"], "y": slot["y"]} for slot in document["slots"] if slot["id"] in payload["targets"]]
        return [{"SetSlotPositions": {"positions": positions}}] if positions else []
    if variant == "SetSlotPositions":
        requested = payload["positions"]
        if not distinct([position["id"] for position in requested]) or not all(finite(position["x"], position["y"]) for position in requested):
            return []
        moved = [slot for slot in document["slots"] if any(position["id"] == slot["id"] and (position["x"], position["y"]) != (slot["x"], slot["y"]) for position in requested)]
        positions = [{"id": slot["id"], "x": slot["x"], "y": slot["y"]} for slot in moved]
        return [{"SetSlotPositions": {"positions": positions}}] if positions else []
    if variant == "ChangeSolver":
        return [{"ChangeSolver": {"solver": document["solver"]}}]
    if variant == "RestrictSlot":
        _, slot = find(document["slots"], payload["id"])
        if slot is None or not known_tiles(document, payload["tileIds"]):
            return []
        released = [{"PinSlot": {"id": slot["id"], "tileId": slot["pinnedTileId"]}}] if releases(slot, canonical(payload["tileIds"])) else []
        return released + [{"RestrictSlot": {"id": slot["id"], "tileIds": slot.get("allowedTileIds", [])}}]
    if variant == "ReplaceContent":
        return [] if content_of(document) == payload["content"] else [{"ReplaceContent": {"content": content_of(document)}}]
    if variant == "SetSlotRestrictions":
        listed = listed_restrictions(document, payload)
        if listed is None or listed == "layout":
            return []
        moves = [(at, slot) for at, slot in enumerate(document["slots"]) if slot["id"] in listed and known_tiles(document, listed[slot["id"]]) and slot.get("allowedTileIds", []) != listed[slot["id"]]]
        released = [(at, slot["pinnedTileId"]) for at, slot in moves if releases(slot, listed[slot["id"]])]
        return pinning(document, released) + restricting(document, [(at, slot.get("allowedTileIds", [])) for at, slot in moves])
    if variant == "SetSlotPins":
        listed = listed_pins(document, payload)
        if listed is None or listed == "layout":
            return []
        return pinning(document, [(at, slot.get("pinnedTileId")) for at, slot in enumerate(document["slots"]) if slot["id"] in listed and pinnable(document, slot, listed[slot["id"]]) and slot.get("pinnedTileId") != listed[slot["id"]]])
    if variant == "ChangeSeed":
        return [{"ChangeSeed": {"seed": document["seed"]}}]
    if variant == "CreateSlot":
        return [{"DeleteSlot": {"id": payload["slot"]["id"]}}]
    if variant == "DeleteSlot":
        index, slot = find(document["slots"], payload["id"])
        if index == -1:
            return []
        steps = [{"CreateSlot": {"slot": slot}}]
        steps += [{"ConnectSlots": {"edge": edge}} for edge in document["edges"] if payload["id"] in (edge["fromSlotId"], edge["toSlotId"])]
        return steps
    if variant == "MoveSlot":
        _, slot = find(document["slots"], payload["id"])
        return [] if slot is None else [{"MoveSlot": {"id": slot["id"], "x": slot["x"], "y": slot["y"]}}]
    if variant == "ResizeSlot":
        _, slot = find(document["slots"], payload["id"])
        return [] if slot is None else [{"ResizeSlot": {"id": slot["id"], "width": slot["width"], "height": slot["height"]}}]
    if variant == "ConnectSlots":
        return [{"DisconnectSlots": {"id": payload["edge"]["id"]}}]
    if variant == "DisconnectSlots":
        _, edge = find(document["edges"], payload["id"])
        return [] if edge is None else [{"ConnectSlots": {"edge": edge}}]
    if variant == "PinSlot":
        _, slot = find(document["slots"], payload["id"])
        if slot is None or not pinnable(document, slot, payload["tileId"]):
            return []
        previous = slot.get("pinnedTileId")
        return [{"UnpinSlot": {"id": slot["id"]}}] if previous is None else [{"PinSlot": {"id": slot["id"], "tileId": previous}}]
    if variant == "UnpinSlot":
        _, slot = find(document["slots"], payload["id"])
        if slot is None or slot.get("pinnedTileId") is None:
            return []
        return [{"PinSlot": {"id": slot["id"], "tileId": slot["pinnedTileId"]}}]
    if variant == "CreateTile":
        return [{"DeleteTile": {"id": payload["tile"]["id"]}}]
    if variant == "DeleteTile":
        identifier = payload["id"]
        _, tile = find(document["tiles"], identifier)
        if tile is None:
            return []
        steps = [{"CreateTile": {"tile": tile}}]
        steps += [{"CreateRule": {"rule": rule}} for rule in document["rules"] if identifier in (rule["tileAId"], rule["tileBId"])]
        pinned = [slot for slot in document["slots"] if slot.get("pinnedTileId") == identifier]
        narrowed = [slot for slot in document["slots"] if identifier in slot.get("allowedTileIds", [])]
        if len(pinned) + len(narrowed) <= 16:
            steps += [{"RestrictSlot": {"id": slot["id"], "tileIds": slot["allowedTileIds"]}} for slot in narrowed]
            steps += [{"PinSlot": {"id": slot["id"], "tileId": identifier}} for slot in pinned]
            return steps
        steps += restricting(document, [(document["slots"].index(slot), slot["allowedTileIds"]) for slot in narrowed])
        steps += pinning(document, [(document["slots"].index(slot), identifier) for slot in pinned])
        return steps
    if variant == "ChangeTileWeight":
        _, tile = find(document["tiles"], payload["tileId"])
        return [] if tile is None else [{"ChangeTileWeight": {"tileId": tile["id"], "weight": tile["weight"]}}]
    if variant == "ChangeTileMedia":
        _, tile = find(document["tiles"], payload["tileId"])
        return [] if tile is None else [{"ChangeTileMedia": {"tileId": tile["id"], "media": tile.get("media")}}]
    if variant == "ChangeTileLabel":
        _, tile = find(document["tiles"], payload["tileId"])
        if tile is None:
            return []
        return [{"ChangeTileLabel": {"tileId": tile["id"], **({"label": tile["label"]} if "label" in tile else {})}}]
    if variant == "ChangeRule":
        _, rule = find(document["rules"], payload["id"])
        if rule is None:
            return []
        return [{"ChangeRule": {"id": rule["id"], "tileAId": rule["tileAId"], "tileBId": rule["tileBId"], **({"relation": rule["relation"]} if "relation" in rule else {}), "allowed": rule["allowed"]}}]
    if variant == "ChangeEdgeRelation":
        _, edge = find(document["edges"], payload["id"])
        return [] if edge is None else [{"ChangeEdgeRelation": {"id": edge["id"], "relation": edge["relation"]}}]
    if variant == "CreateRule":
        return [{"DeleteRule": {"id": payload["rule"]["id"]}}]
    _, rule = find(document["rules"], payload["id"])
    return [] if rule is None else [{"CreateRule": {"rule": rule}}]


# endregion 🔖️Algebra


# region 🔖️Adapter
LEAVES = ("before", "mutation", "diff", "outcome", "after")
"""🧫️ The five committed files a scenario's doc string addresses."""


def variant_of(kind):
    """🐫️ `change-tile-media` → `ChangeTileMedia`, the externally tagged payload's single key."""
    return "".join(word.capitalize() for word in kind.split("-"))


def committed(ctx):
    """🧫️ The committed quintet of this scenario's row, read through the plan's declared fixtures."""
    spec = ctx.doc_json()
    return {leaf: json.loads(ctx.input_bytes(spec[leaf]).decode("utf-8")) for leaf in LEAVES}


def adapter():
    """🧭️ The platform entry point. The reference answers in the ORACLE role only, by Scenario Outline base id —
    registering it as a subject too would make it its own subject and manufacture a green self-comparison. Every law
    `replay()` checks is asserted in role, per row, before the parity phase compares the document it answers."""
    from semio_repo_test import Adapter, Outcome

    def answer(document):
        return Outcome(document, raw=json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))

    def mutate_oracle(ctx):
        kind, leaves = ctx.doc_json()["kind"], committed(ctx)
        if list(leaves["mutation"]) != [variant_of(kind)]:
            raise AssertionError("mutate-%s: the committed payload declares %r" % (kind, list(leaves["mutation"])))
        produced, messages = mutate(leaves["before"], leaves["mutation"])
        if produced != leaves["diff"]:
            raise AssertionError("mutate-%s: the produced diff differs from the committed 🔺️diff" % kind)
        declared = [(row["level"], row["code"]) for row in leaves["outcome"].get("messages", [])]
        if [(row["level"], row["code"]) for row in messages] != declared:
            raise AssertionError("mutate-%s: diagnostics %r differ from the committed 🎯️outcome %r" % (kind, messages, declared))
        after = apply_diff(leaves["before"], produced)
        if after != leaves["after"]:
            raise AssertionError("mutate-%s: the produced diff does not carry before to the committed after-snapshot" % kind)
        if after == leaves["before"] and ("warning", "mutation.no-op") not in declared:
            raise AssertionError("mutate-%s: the vector does not move the document and its outcome declares no no-op" % kind)
        return answer(after)

    def inverse_oracle(ctx):
        kind, leaves = ctx.doc_json()["kind"], committed(ctx)
        produced, _ = mutate(leaves["before"], leaves["mutation"])
        restored = apply_diff(leaves["before"], produced)
        for step in inverse(leaves["before"], leaves["mutation"]):
            step_diff, _ = mutate(restored, step)
            restored = apply_diff(restored, step_diff)
        if restored != leaves["before"]:
            raise AssertionError("inverse-%s: the reference's own inverse did not restore the before-snapshot" % kind)
        return answer(restored)

    return Adapter("python").oracle("mutate", mutate_oracle).oracle("inverse", inverse_oracle)


# endregion 🔖️Adapter


# region 🔖️Replay
FIXTURES = pathlib.Path(__file__).resolve().parents[1] / "🧫️fixtures" / "🧬️mutations"
SOLVES = FIXTURES.parent / "🚧️restricted-solve" / "🔣️.json"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def solutions(document):
    """🧮️ Every complete assignment the restrictions, pins and deny rules admit, by exhaustive enumeration."""
    slots, tiles = document["slots"], [tile["id"] for tile in document["tiles"]]
    domains = [[tile for tile in tiles if tile in (slot.get("allowedTileIds") or tiles) and tile == slot.get("pinnedTileId", tile)] for slot in slots]
    denied = [(rule["tileAId"], rule["tileBId"], rule.get("relation")) for rule in document["rules"] if not rule["allowed"]]
    for choice in itertools.product(*domains):
        assigned = {slot["id"]: tile for slot, tile in zip(slots, choice)}
        pairs = [(assigned[edge["fromSlotId"]], assigned[edge["toSlotId"]], edge["relation"]) for edge in document["edges"]]
        if not any({a, b} == {left, right} and relation in (None, name) for left, right, name in pairs for a, b, relation in denied):
            yield assigned


def replay_solves():
    """🚧️ Holds every restricted-solve case to the single assignment brute force finds, or to none."""
    fixture = read(SOLVES)
    problems = []
    for case in fixture["cases"]:
        document = copy.deepcopy(fixture["snapshot"])
        for slot in document["slots"]:
            if slot["id"] in case["allowedTileIds"]:
                slot["allowedTileIds"] = case["allowedTileIds"][slot["id"]]
        found = list(solutions(document))
        if found != ([] if case["assignments"] is None else [case["assignments"]]):
            problems.append(f"restricted solve {case['name']!r}: brute force finds {found}")
    return problems


def replay():
    """▶️ Replays every committed quintet; returns the list of divergences it found."""
    problems = []
    seen = set()
    for kind_dir in sorted(FIXTURES.iterdir()):
        if not kind_dir.is_dir():
            continue
        seen.add(re.search(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)+$", kind_dir.name).group(0))
        for case_dir in sorted(kind_dir.iterdir()):
            if not case_dir.is_dir():
                continue
            label = f"{kind_dir.name}/{case_dir.name}"
            before = read(case_dir / "📸️snapshot" / "⬅️before" / "🔣️.json")
            after = read(case_dir / "📸️snapshot" / "➡️after" / "🔣️.json")
            mutation = read(case_dir / "🦠️mutation" / "🔣️.json")
            committed_diff = read(case_dir / "🔺️diff" / "🔣️.json")
            outcome = read(case_dir / "🎯️outcome" / "🔣️.json")
            produced_diff, messages = mutate(before, mutation)
            if produced_diff != committed_diff:
                problems.append(f"{label}: produced diff differs from the committed 🔺️diff")
            declared = [(row["level"], row["code"]) for row in outcome.get("messages", [])]
            if [(row["level"], row["code"]) for row in messages] != declared:
                problems.append(f"{label}: diagnostics differ from the committed 🎯️outcome ({messages} vs {declared})")
            produced_after = apply_diff(before, committed_diff)
            if produced_after != after:
                problems.append(f"{label}: the committed diff did not carry before to after")
            restored = apply_diff(before, produced_diff)
            for step in inverse(before, mutation):
                step_diff, _ = mutate(restored, step)
                restored = apply_diff(restored, step_diff)
            if restored != before:
                problems.append(f"{label}: the inverse did not restore the before-snapshot")
            for member in MEMBERS:
                if member not in before:
                    problems.append(f"{label}: the before-snapshot is missing member {member}")
    missing = [kind for kind in KINDS if kind not in seen]
    if missing:
        problems.append(f"no fixture case for: {', '.join(missing)}")
    return problems


def main():
    problems = replay() + replay_solves()
    for problem in problems:
        print(f"✗ {problem}")
    print(f"{'✗' if problems else '✓'} wfc2d oracle: {len(KINDS)} kinds, {len(problems)} divergence(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
# endregion 🔖️Replay
