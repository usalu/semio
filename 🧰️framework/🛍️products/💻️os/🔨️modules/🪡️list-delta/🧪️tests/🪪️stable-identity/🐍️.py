#!/usr/bin/env python3
"""🪪️ Oracle of the stable-identity case: python-jsonpatch, the RFC 6902 implementation, replays the committed vectors.

Whole-row replacements become ``test`` and ``replace`` operations over the rows keyed by identity: the ``test`` pins the
immutable identity, so a renamed or colliding row is refused, and ``replace`` refuses a missing target. A patch is applied to a
copy, so a refusal leaves the base untouched. The inverse of an accepted patch is the patch ``make_patch`` derives from the
result back to the base. Nested removals are base coordinates and insertions after coordinates, so removals are applied from
the highest index down and insertions from the lowest up; a move is a removal and an insertion of the same row.

@see https://python-json-patch.readthedocs.io/
@see https://www.rfc-editor.org/rfc/rfc6902
@see ../../🧫️fixtures/🪪️stable-identity/🔣️.json
@see ../../🧫️fixtures/🪆️nested-inverse/🔣️.json
"""

# region 🔖️Imports
import json

import jsonpatch

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
IDENTITY = "shared://🪪️stable-identity/🔣️.json"
NESTED = "shared://🪆️nested-inverse/🔣️.json"
REFUSALS = (jsonpatch.JsonPatchException, jsonpatch.JsonPointerException)


def pointer(*parts):
    """📍️ The RFC 6901 pointer of the parts, escaped by the pointer class jsonpatch resolves its operations through."""
    return jsonpatch.JsonPointer.from_parts([str(part) for part in parts]).path


def apply(document, operations):
    """⚙️ The document after the operations, applied to a copy; ``None`` when the patch refuses."""
    try:
        return jsonpatch.apply_patch(document, operations, in_place=False)
    except REFUSALS:
        return None


def restore(after, base):
    """🔁️ The base rebuilt from the result by the patch that turns the result back into it."""
    return jsonpatch.make_patch(after, base).apply(after)


def keyed(rows):
    """🗝️ The rows keyed by identity, in order."""
    return {row["id"]: row for row in rows}


def replacements(vector):
    """🪪️ The operations of every whole-row patch, in order."""
    operations = []
    for patch in vector["patches"]:
        operations.append({"op": "test", "path": pointer(patch["target"], "id"), "value": patch["row"]["id"]})
        operations.append({"op": "replace", "path": pointer(patch["target"]), "value": patch["row"]})
    return operations


def agree(vector, produced):
    """⚖️ The fixture's own claim about the replay, checked before it is projected."""
    if produced.get("accepted", True) != vector.get("accepted", True) or produced["rows"] != vector["expected"]:
        raise AssertionError("%s: the reference disagrees with the committed vector" % vector["id"])


def whole_rows(vector):
    """🪪️ Acceptance, resulting rows and restored rows of one whole-row vector."""
    base = keyed(vector["base"])
    after = apply(base, replacements(vector))
    rows = list(after.values()) if after is not None else vector["base"]
    restored = list(restore(after, base).values()) if after is not None else vector["base"]
    produced = {"accepted": after is not None, "rows": rows, "restored": restored}
    agree(vector, produced)
    return produced


def removals(rows, patch):
    """➖️ The removal operations of one nested patch, highest base index first."""
    return [{"op": "remove", "path": pointer(entry["index"])} for entry in sorted(patch["removed"] + [{"index": move["from"]} for move in patch["moved"]], key=lambda entry: -entry["index"])]


def insertions(rows, patch):
    """➕️ The insertion operations of one nested patch, lowest after index first."""
    moved = [{"index": move["to"], "row": next(row for row in rows if row["id"] == move["id"])} for move in patch["moved"]]
    return [{"op": "add", "path": pointer(entry["index"]), "value": entry["row"]} for entry in sorted(patch["inserted"] + moved, key=lambda entry: entry["index"])]


def nested_step(row, patch):
    """🪆️ One parent row after one patch: its scalars, then the structure of its nested list, then the patches of nested rows."""
    row = {**row}
    for field in ("value", "label"):
        if patch.get(field) is not None:
            row[field] = patch[field]
    parts = patch.get("parts")
    if parts is None:
        return row
    rows = apply(row["parts"], removals(row["parts"], parts) + insertions(row["parts"], parts))
    if rows is None:
        raise AssertionError("the structural operations of a nested patch were refused")
    for entry in parts["modified"]:
        position = next(index for index, part in enumerate(rows) if part["id"] == entry["id"])
        rows = apply(rows, [{"op": "replace", "path": pointer(position, field), "value": value} for field, value in entry["patch"].items() if value is not None])
    return {**row, "parts": rows}


def nested_rows(vector):
    """🪆️ Forward, restored, composed and composed-restored rows of one nested vector."""
    base = vector["base"]
    current = {row["id"]: row for row in base}
    for modification in vector["patches"]:
        current[modification["id"]] = nested_step(current[modification["id"]], modification["patch"])
    forward = list(current.values())
    if forward != vector["expected"]:
        raise AssertionError("%s: the reference disagrees with the committed vector" % vector["id"])
    restored = restore(forward, base)
    return {"forward": forward, "restored": restored, "composed": forward, "composedRestored": restored}


# endregion 🔖️Reference


# region 🔖️Handlers
def committed(ctx, uri):
    """🧫️ The committed vectors."""
    return json.loads(ctx.input_bytes(uri))["vectors"]


def whole_row_replay(ctx):
    """🪪️ Every whole-row vector replayed by RFC 6902."""
    return Outcome({vector["id"]: whole_rows(vector) for vector in committed(ctx, IDENTITY)})


def nested_replay(ctx):
    """🪆️ Every nested vector replayed by RFC 6902."""
    return Outcome({vector["id"]: nested_rows(vector) for vector in committed(ctx, NESTED)})


# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: python-jsonpatch is the reference, the Rust crate is judged against it."""
    return Adapter("python").oracle("whole-row-replay-preserves-identities", whole_row_replay).oracle("nested-patches-compose-and-invert", nested_replay)


# endregion 🔖️Registration
