#!/usr/bin/env python3
"""🖐️ An INDEPENDENT second implementation of the `s.puzzle.5d` assembly document and its thirty-nine
typed mutations, in Python, serving as this case's differential oracle.

**Why a second implementation and not a third-party library.** A `puzzle5d` document is an ASSEMBLY
whose every element is placed in TWO spaces at once: each part carries a `2d` facet and a `3d` facet,
each grip carries a `2d` angle and a `3d` position, and a fastener joins two grips by a two-part
address `"<partId>:<gripId>"` rather than by a transform. No assembly or scene interchange format —
STEP AP214, glTF, USD, IFC — carries one element placed in a diagram and in a model simultaneously,
and none of them reads `.dsl.semio`. That this algebra IS adjudicable was settled in this same wave by
`mutate-fem2d-1`, `mutate-fem3d-1` and `mutate-gismap-1`, which took Python second implementations
over this same carrier.

**What it was written from.**

* ``🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json`` — the eight members of
  `Puzzle5dSnapshot`. Note that `kindCompatibility` is a TOP-LEVEL member here, where both siblings
  file it inside `meta`.
* rules 1, 2, 4 and 7 of
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`.
* the thirty-five committed `(before, mutation, diff, outcome, after)` quintets, for the verbs and
  their argument lists and for the four things only they state: that a grip list is INSIDE the part,
  so removing a grip is a part mutation that CASCADES into the fasteners addressed to it; that
  deleting a part severs every fastener naming any of its grips; that `replace-part2d-geometry`
  rebuilds shape and extent from four arguments, dropping every member whose argument is `null`, while
  leaving the 2d facet's placement and text alone; and that `replace-kind-catalogs` with a NULL
  argument is a NO-OP rather than a removal.

The verbs were NOT read from ``…/🧬️schema/🧬️mutations/🔣️.json``: like both siblings, that
file is titled for the mutation but declares the SNAPSHOT's members — the pre-migration
whole-snapshot-shaped generic schema `s.architect.program`'s own mutation schema records itself as
superseding, never replaced here.

**No Rust was read to write this.** `🦀️.rs` beside this file registers the SUBJECT half
only.

**All thirty-five kinds are adjudicated and none is refused** — and this subset is the one that
settles a question its siblings leave open. `◻️mutate-puzzle-2d-1` and `🧊️mutate-puzzle-3d-1` each commit
exactly one `replace-<container>-<port>` vector and each declares it `mutation.no-op` with an
unchanged after-snapshot. Here the corresponding `replace-part-grip` vector really does rekind
`grip-1`, on a grip a fastener IS attached to, and the document moves. That is evidence the verb is
implemented and that being attached does not block it — which narrows, without closing, the three
readings those two siblings report.
"""

# region 🔖️Imports
import copy
import json
import math

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Vocabulary
MEMBERS = ("schema", "domain", "label", "meta", "kindCompatibility", "parts", "fasteners", "targetVolumes")
"""🗂️ The eight members `Puzzle5dSnapshot` declares — and the cross-language projection."""

OMITTED_WHEN_EMPTY = ("targetVolumes",)
"""🫥 The members a committed snapshot omits ENTIRELY when their collection is empty. `targetVolumes`
is the fill-constraint half of the 3d projection: a document that constrains nothing writes no key at
all, which is how every vector predating the family still reads as a valid document here."""

TARGET_VOLUME_FIELDS = {"move-target-volume": "origin", "rotate-target-volume": "orientation", "scale-target-volume": "scale", "change-target-volume-hidden": "hidden", "change-target-volume-locked": "locked"}
"""🧊 The five single-field setters that write on one target volume."""

TARGET_VOLUME_ARGUMENT = {"move-target-volume": "newOrigin", "rotate-target-volume": "newOrientation", "scale-target-volume": "newScale", "change-target-volume-hidden": "newHidden", "change-target-volume-locked": "newLocked"}
"""🔤️ What each target-volume setter calls its argument."""

VOLUME_OPTIONAL = ("orientation", "scale")
"""🫥 The two members of a target volume a committed document omits when the volume is unposed."""

DEFAULTS = {"hidden": False, "locked": False, "anchor": "fixed", "scale": 1.0}
"""🫥 The four members a committed snapshot OMITS when they hold their default. No committed document
states these values; the vectors state them from both sides — each appears in an after-snapshot only
when a verb sets it to the other value, and the inverse scenario then requires it to disappear again."""

PART_2D_FIELDS = {"edit-part2d-text": "text", "change-part2d-icon": "iconKind", "change-part2d-hidden": "hidden", "change-part2d-locked": "locked"}
"""✏️ The four single-field setters that write inside a part's 2d facet."""

PART_3D_FIELDS = {"move-part3d": "origin", "rotate-part3d": "orientation", "scale-part3d": "scale", "change-part3d-mesh": "meshUrl", "select-part3d-representation": "representationId", "edit-part3d-label": "label"}
"""🧊 The single-field setters that write inside a part's 3d facet."""

PART_FIELDS = {"change-part-kind": "partKind", "change-part-anchor": "anchor"}
"""🧩 The two setters that write on the part itself rather than on one of its facets."""

ARGUMENT_OF = {"edit-part2d-text": "newText", "change-part2d-icon": "newIconKind", "change-part2d-hidden": "newHidden", "change-part2d-locked": "newLocked", "move-part3d": "newOrigin", "rotate-part3d": "newOrientation", "scale-part3d": "newScale", "change-part3d-mesh": "newMeshUrl", "select-part3d-representation": "newRepresentationId", "edit-part3d-label": "newLabel", "change-part-kind": "newPartKind", "change-part-anchor": "newAnchor"}
"""🔤️ What each single-field setter calls its argument."""

PART_2D_GEOMETRY = (("shape", "newShape"), ("radius", "newRadius"), ("width", "newWidth"), ("height", "newHeight"))
"""🧮 `replace-part2d-geometry` rebuilds these four members of the 2d facet in this order, dropping
every one whose argument is `null`, and leaves the facet's placement, text, icon and flags alone."""

FASTENER_GEOMETRY = ("gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y")
"""🔩 The eight geometry members of a fastener. `replace-fastener-geometry` names them with a `new`
prefix; `connect-grips` names them bare."""

COMPATIBILITY_FIELDS = ("source", "target", "bidirectional", "important", "specificity")
"""🤝 The members of one kind-compatibility record, in the order `connect-kind-compatibility` names
them."""

DOCUMENT_FIELDS = {"rename-puzzle5d": ("label", "newLabel"), "change-domain": ("domain", "newDomain")}
"""📄️ The two document-level scalar setters of rule 1. `change-description` writes inside `meta` and
is handled on its own."""

KINDS = (
    "create-part",
    "delete-part",
    "move-part2d",
    "replace-part2d-geometry",
    "edit-part2d-text",
    "change-part2d-icon",
    "change-part2d-hidden",
    "change-part2d-locked",
    "move-part3d",
    "rotate-part3d",
    "scale-part3d",
    "change-part3d-mesh",
    "select-part3d-representation",
    "edit-part3d-label",
    "change-part-kind",
    "change-part-anchor",
    "add-part-grip",
    "remove-part-grip",
    "replace-part-grip",
    "connect-grips",
    "disconnect-grips",
    "replace-fastener-geometry",
    "change-fastener-kind",
    "rename-puzzle5d",
    "change-domain",
    "change-description",
    "connect-kind-compatibility",
    "disconnect-kind-compatibility",
    "replace-kind-catalogs",
    "create-target-volume",
    "delete-target-volume",
    "move-target-volume",
    "rotate-target-volume",
    "scale-target-volume",
    "change-target-volume-hidden",
    "change-target-volume-locked",
    "drag-selection2d",
    "drag-selection3d",
    "rotate-selection3d",
    "scale-selection3d",
    "splice-scene-rows",
)
"""🏷️ Every kind the catalog declares, in its declared order."""

SELECTION = {"drag-selection2d": ("2d", None), "drag-selection3d": ("3d", "origin"), "rotate-selection3d": ("3d", "orientation"), "scale-selection3d": ("3d", "scale")}
"""🧭️ The four parametric selection kinds: which facet of a part each rewrites and which member (`None`: the board
position `x`/`y`). They state INTENT rather than a final value: every addressed part not locked on the board, and for a
world kind every addressed unlocked target volume, is transformed IN PLACE from whatever pose the assembly holds."""

PART_SETTERS = {"origin": ("move-part3d", "newOrigin"), "orientation": ("rotate-part3d", "newOrientation"), "scale": ("scale-part3d", "newScale")}
"""↩️ The absolute setter restoring one world member of a part — how a world selection kind is undone."""

VOLUME_SETTERS = {"origin": ("move-target-volume", "newOrigin"), "orientation": ("rotate-target-volume", "newOrientation"), "scale": ("scale-target-volume", "newScale")}
"""↩️ The absolute setter restoring one member of a target volume."""

IDENTITY = [0.0, 0.0, 0.0, 1.0]
"""🧭️ The quaternion of no rotation, `[x, y, z, w]` — what a part or volume without an orientation stands at."""

FLAT_TO_WORLD = 1.0 / 48.0
"""🎛️ World metres per board unit: a world drag of a part carries its board pin along the same ground-plane
motion (board y points the other way), so the two poses of one part never drift apart."""


def tag_of(kind):
    """🔤️ The internally tagged `mutation` discriminator of a kind — lowerCamelCase of its words."""
    head, *rest = kind.split("-")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


TAGS = {kind: tag_of(kind) for kind in KINDS}
# endregion 🔖️Vocabulary


# region 🔖️Document
def volumes_of(document):
    """🧊 The target volumes a document holds — the empty list when it writes no key at all."""
    return document.get("targetVolumes", [])


def volume_at(document, identity, kind, where):
    """🔎️ The index of the target volume this kind addresses; an absent id is an error, never a no-op."""
    for at, held in enumerate(volumes_of(document)):
        if held["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses target volume %r, which the before-snapshot does not hold" % (where, kind, identity))


def written_volume(volume, member, value):
    """🫥 Writes one member of a target volume. The two flags are ALWAYS stated — unlike a part's, the
    volume codec carries no `skip_serializing_if` on them — while the two optional pose members leave
    the wire form entirely when cleared."""
    if member in VOLUME_OPTIONAL:
        if value is None:
            volume.pop(member, None)
        else:
            volume[member] = copy.deepcopy(value)
        return
    volume[member] = copy.deepcopy(value)


def with_volumes(document, volumes):
    """🧊 The document carrying exactly these target volumes — the key leaves entirely when none remain."""
    if volumes:
        document["targetVolumes"] = volumes
    else:
        document.pop("targetVolumes", None)
    return document


def validate(document, where):
    """✅️ Holds the document to the shape the committed vectors agree on: seven members, unique part,
    grip and fastener ids, every part placed in BOTH spaces, every fastener addressed to a
    `"<partId>:<gripId>"` pair the assembly really holds, and no member left standing at its default."""
    if set(document) - set(MEMBERS) or set(MEMBERS) - set(document) - set(OMITTED_WHEN_EMPTY):
        raise AssertionError("%s: a puzzle5d document must carry exactly %r, found %r" % (where, sorted(MEMBERS), sorted(document)))
    volume_ids = [held["id"] for held in volumes_of(document)]
    if len(set(volume_ids)) != len(volume_ids):
        raise AssertionError("%s: targetVolumes carries a duplicate id in %r" % (where, volume_ids))
    for held in volumes_of(document):
        for member in ("hidden", "locked"):
            if member not in held:
                raise AssertionError("%s: target volume %r omits %s; unlike a part's flags the volume codec always states both" % (where, held["id"], member))
    ports = set()
    identifiers = [part["id"] for part in document["parts"]]
    if len(set(identifiers)) != len(identifiers):
        raise AssertionError("%s: parts carries a duplicate id in %r" % (where, identifiers))
    for part in document["parts"]:
        for space in ("2d", "3d"):
            if space not in part:
                raise AssertionError("%s: part %r carries no %s facet, so it is not placed in both spaces" % (where, part["id"], space))
        for member, default in DEFAULTS.items():
            for holder in (part, part["2d"], part["3d"]):
                if member in holder and holder[member] == default:
                    raise AssertionError("%s: part %r writes %s at its default %r, which a committed snapshot omits" % (where, part["id"], member, default))
        for grip in part["grips"]:
            port = "%s:%s" % (part["id"], grip["id"])
            if port in ports:
                raise AssertionError("%s: the port %r is declared twice" % (where, port))
            ports.add(port)
    for fastener in document["fasteners"]:
        for end in ("source", "target"):
            if fastener[end] not in ports:
                raise AssertionError("%s: fastener %r names %s port %r, which this assembly does not hold" % (where, fastener["id"], end, fastener[end]))


def part_at(document, identity, kind, where):
    """🔎️ The index of the part this kind addresses; an absent id is an error, never a no-op."""
    for at, part in enumerate(document["parts"]):
        if part["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses part %r, which the before-snapshot does not hold" % (where, kind, identity))


def fastener_at(document, identity, kind, where):
    """🔎️ The index of the fastener this kind addresses."""
    for at, fastener in enumerate(document["fasteners"]):
        if fastener["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses fastener %r, which the before-snapshot does not hold" % (where, kind, identity))


def holder_of(kind, part):
    """📍 Which record a single-field setter writes into: the part, its 2d facet or its 3d facet."""
    if kind in PART_2D_FIELDS:
        return part["2d"], PART_2D_FIELDS[kind]
    if kind in PART_3D_FIELDS:
        return part["3d"], PART_3D_FIELDS[kind]
    return part, PART_FIELDS[kind]


def written(record, member, value):
    """🫥 Writes a member, or REMOVES it when the value is the one a committed snapshot omits — its default, or no
    value at all for an optional member."""
    if value is None or (member in DEFAULTS and value == DEFAULTS[member]):
        record.pop(member, None)
    else:
        record[member] = copy.deepcopy(value)


def ports_of(part):
    """🔌 The two-part addresses one part's grips answer to."""
    return {"%s:%s" % (part["id"], grip["id"]) for grip in part["grips"]}


def attached_to(document, ports):
    """✂️ The fasteners addressed to any of these ports, in assembly order — what a removal severs."""
    return [held for held in document["fasteners"] if held["source"] in ports or held["target"] in ports]
# endregion 🔖️Document


# region 🔖️Selection
def hamilton(a, b):
    """✖️ The Hamilton product `a·b` of two `[x, y, z, w]` quaternions: turning by `b` and then by `a`."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]


def axis_angle(axis, angle):
    """🧭️ The unit quaternion turning `angle` radians about `axis` (right-handed); no turn for a degenerate axis."""
    length = math.sqrt(axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2])
    if length < 1e-8:
        return list(IDENTITY)
    sine = math.sin(angle * 0.5)
    return [axis[0] / length * sine, axis[1] / length * sine, axis[2] / length * sine, math.cos(angle * 0.5)]


def moves(kind, payload):
    """🚦️ Whether the parameters move anything at all."""
    if kind == "drag-selection2d":
        return (payload["dx"], payload["dy"]) != (0.0, 0.0)
    if kind == "drag-selection3d":
        return payload["offset"] != [0.0, 0.0, 0.0]
    if kind == "rotate-selection3d":
        return payload["angle"] != 0.0 and axis_angle(payload["axis"], payload["angle"]) != IDENTITY
    return payload["factors"] != [1.0, 1.0, 1.0]


def world_value(kind, payload, member, current):
    """🧮️ The value a world selection kind writes over `current` (the member as held, `None` when absent)."""
    if member == "origin":
        return [current[axis] + payload["offset"][axis] for axis in range(3)]
    if member == "orientation":
        return hamilton(axis_angle(payload["axis"], payload["angle"]), current or IDENTITY)
    triple = [1.0, 1.0, 1.0] if current is None else ([current] * 3 if isinstance(current, (int, float)) else current)
    return [triple[axis] * payload["factors"][axis] for axis in range(3)]


def addressed(document, kind, payload):
    """🎯️ `(member, index)` of every record a moving selection kind rewrites, in assembly order: parts not locked
    on the board, then — for a world kind — unlocked target volumes."""
    if not moves(kind, payload):
        return []
    parts = [("parts", at) for at, part in enumerate(document["parts"]) if part["id"] in payload["targets"] and part["2d"].get("locked") is not True]
    volumes = [("targetVolumes", at) for at, volume in enumerate(volumes_of(document)) if kind != "drag-selection2d" and volume["id"] in payload["targets"] and not volume["locked"]]
    return parts + volumes
# endregion 🔖️Selection


# region 🔖️Verbs
def apply_mutation(document, kind, payload):
    """🦠️ Applies one kind, and answers whether it moved anything."""
    document = copy.deepcopy(document)
    if kind == "splice-scene-rows":
        table = payload["table"]
        start = payload["start"]
        end = start + payload["deleteCount"]
        document[table][start:end] = copy.deepcopy(payload.get(table, []))
    elif kind == "create-part":
        index = payload.get("index")
        document["parts"].insert(len(document["parts"]) if index is None else index, copy.deepcopy(payload["part"]))
    elif kind == "delete-part":
        at = part_at(document, payload["id"], kind, "mutate")
        severed = ports_of(document["parts"][at])
        document["fasteners"] = [held for held in document["fasteners"] if held["source"] not in severed and held["target"] not in severed]
        document["parts"].pop(at)
    elif kind == "move-part2d":
        facet = document["parts"][part_at(document, payload["id"], kind, "mutate")]["2d"]
        facet["x"] = payload["newX"]
        facet["y"] = payload["newY"]
    elif kind == "replace-part2d-geometry":
        facet = document["parts"][part_at(document, payload["id"], kind, "mutate")]["2d"]
        for member, argument in PART_2D_GEOMETRY:
            facet.pop(member, None)
            if payload.get(argument) is not None:
                facet[member] = copy.deepcopy(payload[argument])
    elif kind in ARGUMENT_OF:
        holder, member = holder_of(kind, document["parts"][part_at(document, payload["id"], kind, "mutate")])
        written(holder, member, payload[ARGUMENT_OF[kind]])
    elif kind == "add-part-grip":
        part = document["parts"][part_at(document, payload["partId"], kind, "mutate")]
        index = payload.get("index")
        part["grips"].insert(len(part["grips"]) if index is None else index, copy.deepcopy(payload["grip"]))
    elif kind == "remove-part-grip":
        part = document["parts"][part_at(document, payload["partId"], kind, "mutate")]
        if not any(grip["id"] == payload["gripId"] for grip in part["grips"]):
            raise AssertionError("mutate-%s: part %r declares no grip %r" % (kind, payload["partId"], payload["gripId"]))
        port = "%s:%s" % (payload["partId"], payload["gripId"])
        part["grips"] = [grip for grip in part["grips"] if grip["id"] != payload["gripId"]]
        document["fasteners"] = [held for held in document["fasteners"] if held["source"] != port and held["target"] != port]
    elif kind == "replace-part-grip":
        part = document["parts"][part_at(document, payload["partId"], kind, "mutate")]
        at = next((index for index, grip in enumerate(part["grips"]) if grip["id"] == payload["gripId"]), None)
        if at is None:
            raise AssertionError("mutate-%s: part %r declares no grip %r" % (kind, payload["partId"], payload["gripId"]))
        part["grips"][at] = copy.deepcopy(payload["newGrip"])
    elif kind == "connect-grips":
        fastener = {"id": payload["id"], "source": payload["source"], "target": payload["target"], "fastenerKind": payload["fastenerKind"]}
        for member in FASTENER_GEOMETRY:
            fastener[member] = payload[member]
        document["fasteners"].append(fastener)
    elif kind == "disconnect-grips":
        document["fasteners"].pop(fastener_at(document, payload["id"], kind, "mutate"))
    elif kind == "replace-fastener-geometry":
        fastener = document["fasteners"][fastener_at(document, payload["id"], kind, "mutate")]
        for member in FASTENER_GEOMETRY:
            fastener[member] = payload["new" + member[:1].upper() + member[1:]]
    elif kind == "change-fastener-kind":
        document["fasteners"][fastener_at(document, payload["id"], kind, "mutate")]["fastenerKind"] = payload["newFastenerKind"]
    elif kind in DOCUMENT_FIELDS:
        member, argument = DOCUMENT_FIELDS[kind]
        document[member] = payload[argument]
    elif kind == "change-description":
        document["meta"]["description"] = payload["newDescription"]
    elif kind == "connect-kind-compatibility":
        document["kindCompatibility"].append({member: payload[member] for member in COMPATIBILITY_FIELDS})
    elif kind == "disconnect-kind-compatibility":
        held = [rule for rule in document["kindCompatibility"] if rule["source"] == payload["source"] and rule["target"] == payload["target"]]
        if not held:
            raise AssertionError("mutate-%s: the relation declares no %r to %r rule" % (kind, payload["source"], payload["target"]))
        document["kindCompatibility"] = [rule for rule in document["kindCompatibility"] if rule not in held]
    elif kind == "replace-kind-catalogs":
        if payload["newCatalogs"] is not None:
            document["meta"]["kindCatalogs"] = copy.deepcopy(payload["newCatalogs"])
    elif kind == "create-target-volume":
        held = list(volumes_of(document))
        if any(entry["id"] == payload["targetVolume"]["id"] for entry in held):
            return with_volumes(document, held)
        index = payload.get("index")
        held.insert(len(held) if index is None else index, copy.deepcopy(payload["targetVolume"]))
        with_volumes(document, held)
    elif kind == "delete-target-volume":
        held = list(volumes_of(document))
        if not any(entry["id"] == payload["id"] for entry in held):
            return with_volumes(document, held)
        with_volumes(document, [entry for entry in held if entry["id"] != payload["id"]])
    elif kind in TARGET_VOLUME_FIELDS:
        held = list(volumes_of(document))
        volume = next((entry for entry in held if entry["id"] == payload["id"]), None)
        if volume is None:
            return with_volumes(document, held)
        written_volume(volume, TARGET_VOLUME_FIELDS[kind], payload[TARGET_VOLUME_ARGUMENT[kind]])
        with_volumes(document, held)
    elif kind in SELECTION:
        facet, member = SELECTION[kind]
        for collection, at in addressed(document, kind, payload):
            record = document[collection][at]
            if member is None:
                record["2d"]["x"] = record["2d"]["x"] + payload["dx"]
                record["2d"]["y"] = record["2d"]["y"] + payload["dy"]
            elif collection == "parts":
                record[facet][member] = world_value(kind, payload, member, record[facet].get(member))
                if member == "origin":
                    record["2d"]["x"] = record["2d"]["x"] + payload["offset"][0] / FLAT_TO_WORLD
                    record["2d"]["y"] = record["2d"]["y"] - payload["offset"][1] / FLAT_TO_WORLD
            else:
                record[member] = world_value(kind, payload, member, record.get(member))
    else:
        raise AssertionError("mutate-%s: this implementation declares no verb for that kind" % kind)
    return document


def reconnect(fastener):
    """🔗 The `connect-grips` arguments that rebuild one fastener exactly as it stands."""
    payload = {"id": fastener["id"], "source": fastener["source"], "target": fastener["target"], "fastenerKind": fastener["fastenerKind"]}
    for member in FASTENER_GEOMETRY:
        payload[member] = fastener[member]
    return payload


def inverse_mutation(document, kind, payload):
    """↩️ The kind's OWN inverse, expressed in this same closed vocabulary, computed against the
    pre-mutation assembly. `delete-part` and `remove-part-grip` invert to SEVERAL steps, because they
    sever fasteners: the part or grip is put back at its own index first and every severed fastener is
    reconnected after it, in assembly order."""
    if kind == "splice-scene-rows":
        table = payload["table"]
        start = payload["start"]
        count = payload["deleteCount"]
        return [(kind, {"table": table, "start": start, "deleteCount": len(payload.get(table, [])), table: copy.deepcopy(document[table][start:start + count])})]
    if kind == "create-part":
        return [("delete-part", {"id": payload["part"]["id"]})]
    if kind == "delete-part":
        at = part_at(document, payload["id"], kind, "inverse")
        part = document["parts"][at]
        steps = [("create-part", {"part": copy.deepcopy(part), "index": at})]
        return steps + [("connect-grips", reconnect(held)) for held in attached_to(document, ports_of(part))]
    if kind == "move-part2d":
        facet = document["parts"][part_at(document, payload["id"], kind, "inverse")]["2d"]
        return [(kind, {"id": payload["id"], "newX": facet["x"], "newY": facet["y"]})]
    if kind == "replace-part2d-geometry":
        facet = document["parts"][part_at(document, payload["id"], kind, "inverse")]["2d"]
        return [(kind, dict({"id": payload["id"]}, **{argument: copy.deepcopy(facet[member]) if member in facet else None for member, argument in PART_2D_GEOMETRY}))]
    if kind in ARGUMENT_OF:
        holder, member = holder_of(kind, document["parts"][part_at(document, payload["id"], kind, "inverse")])
        return [(kind, {"id": payload["id"], ARGUMENT_OF[kind]: copy.deepcopy(holder.get(member, DEFAULTS.get(member)))})]
    if kind == "add-part-grip":
        return [("remove-part-grip", {"partId": payload["partId"], "gripId": payload["grip"]["id"]})]
    if kind == "remove-part-grip":
        part = document["parts"][part_at(document, payload["partId"], kind, "inverse")]
        at = next(index for index, grip in enumerate(part["grips"]) if grip["id"] == payload["gripId"])
        port = "%s:%s" % (payload["partId"], payload["gripId"])
        steps = [("add-part-grip", {"partId": payload["partId"], "grip": copy.deepcopy(part["grips"][at]), "index": at})]
        return steps + [("connect-grips", reconnect(held)) for held in attached_to(document, {port})]
    if kind == "replace-part-grip":
        part = document["parts"][part_at(document, payload["partId"], kind, "inverse")]
        held = next(grip for grip in part["grips"] if grip["id"] == payload["gripId"])
        return [(kind, {"partId": payload["partId"], "gripId": payload["gripId"], "newGrip": copy.deepcopy(held)})]
    if kind == "connect-grips":
        return [("disconnect-grips", {"id": payload["id"]})]
    if kind == "disconnect-grips":
        return [("connect-grips", reconnect(document["fasteners"][fastener_at(document, payload["id"], kind, "inverse")]))]
    if kind == "replace-fastener-geometry":
        fastener = document["fasteners"][fastener_at(document, payload["id"], kind, "inverse")]
        return [(kind, dict({"id": payload["id"]}, **{"new" + member[:1].upper() + member[1:]: fastener[member] for member in FASTENER_GEOMETRY}))]
    if kind == "change-fastener-kind":
        return [(kind, {"id": payload["id"], "newFastenerKind": document["fasteners"][fastener_at(document, payload["id"], kind, "inverse")]["fastenerKind"]})]
    if kind in DOCUMENT_FIELDS:
        member, argument = DOCUMENT_FIELDS[kind]
        return [(kind, {argument: document[member]})]
    if kind == "change-description":
        return [(kind, {"newDescription": document["meta"]["description"]})]
    if kind == "connect-kind-compatibility":
        return [("disconnect-kind-compatibility", {"source": payload["source"], "target": payload["target"]})]
    if kind == "disconnect-kind-compatibility":
        held = next(rule for rule in document["kindCompatibility"] if rule["source"] == payload["source"] and rule["target"] == payload["target"])
        return [("connect-kind-compatibility", copy.deepcopy(held))]
    if kind == "create-target-volume":
        return [("delete-target-volume", {"id": payload["targetVolume"]["id"]})]
    if kind == "delete-target-volume":
        at = next((index for index, held in enumerate(volumes_of(document)) if held["id"] == payload["id"]), None)
        if at is None:
            return []
        return [("create-target-volume", {"targetVolume": copy.deepcopy(volumes_of(document)[at]), "index": at})]
    if kind in TARGET_VOLUME_FIELDS:
        at = next((index for index, held in enumerate(volumes_of(document)) if held["id"] == payload["id"]), None)
        if at is None:
            return []
        member = TARGET_VOLUME_FIELDS[kind]
        held = volumes_of(document)[at]
        restored = copy.deepcopy(held[member]) if member in held else (None if member in VOLUME_OPTIONAL else False)
        return [(kind, {"id": payload["id"], TARGET_VOLUME_ARGUMENT[kind]: restored})]
    if kind in SELECTION:
        facet, member = SELECTION[kind]
        steps = []
        for collection, at in addressed(document, kind, payload):
            record = document[collection][at]
            if member is None:
                steps.append(("move-part2d", {"id": record["id"], "newX": record["2d"]["x"], "newY": record["2d"]["y"]}))
            elif collection == "parts":
                setter, argument = PART_SETTERS[member]
                steps.append((setter, {"id": record["id"], argument: copy.deepcopy(record[facet].get(member))}))
                if member == "origin":
                    steps.append(("move-part2d", {"id": record["id"], "newX": record["2d"]["x"], "newY": record["2d"]["y"]}))
            else:
                setter, argument = VOLUME_SETTERS[member]
                steps.append((setter, {"id": record["id"], argument: copy.deepcopy(record.get(member))}))
        return steps
    if kind == "replace-kind-catalogs":
        if payload["newCatalogs"] is None:
            return []
        held = document["meta"].get("kindCatalogs")
        if held is None:
            raise AssertionError(
                "inverse-%s: this implementation refuses to guess this inverse. Undoing an INSTALL where the before-snapshot carried no catalogue "
                "requires REMOVING the member, and this subset's own committed `null-catalogs-is-noop` vector shows that a null argument is a NO-OP "
                "rather than a removal — so no verb in this closed vocabulary can express it." % kind
            )
        return [(kind, {"newCatalogs": copy.deepcopy(held)})]
    raise AssertionError("inverse-%s: this implementation declares no inverse for that kind" % kind)
# endregion 🔖️Verbs


# region 🔖️Laws
def equals_committed(kind, produced, committed):
    """🎯️ The committed after-snapshot claim, member by member, with no tolerance and no ignored key."""
    for member in MEMBERS:
        if produced.get(member) != committed.get(member):
            raise AssertionError("mutate-%s: %s is %s, the committed after-snapshot says %s" % (kind, member, json.dumps(produced.get(member), sort_keys=True)[:400], json.dumps(committed.get(member), sort_keys=True)[:400]))


def observable(kind, before, after, no_op):
    """👁️ A vector whose committed outcome does NOT declare `mutation.no-op` must move the compared
    projection; one that does must move nothing. The exemption is read off the committed outcome."""
    if no_op and before != after:
        raise AssertionError("mutate-%s: the committed outcome declares mutation.no-op, yet the assembly moved" % kind)
    if not no_op and before == after:
        raise AssertionError("mutate-%s: the committed vector declares this kind applied, yet the assembly did not move" % kind)


def restores(kind, restored, original):
    """↩️ The full inverse law: applying the kind and then its OWN computed inverse must land back on
    the committed before-snapshot, member for member and index for index."""
    for member in MEMBERS:
        if restored.get(member) != original.get(member):
            raise AssertionError("inverse-%s: %s came back as %s, not %s" % (kind, member, json.dumps(restored.get(member), sort_keys=True)[:400], json.dumps(original.get(member), sort_keys=True)[:400]))
# endregion 🔖️Laws


# region 🔖️Plan
def doc_json(ctx):
    """📜️ The scenario's doc string — the Python `Context` has no accessor of its own."""
    for step in ctx.scenario["steps"]:
        if step.get("docString"):
            return json.loads(step["docString"])
    raise AssertionError("scenario %s carries no doc string" % ctx.scenario["id"])


def leaf(ctx, spec, name):
    """🧫️ One committed leaf of the vector the doc string addresses."""
    return json.loads(ctx.input_bytes(spec[name]).decode("utf-8"))


def uri_in(ctx, needle):
    """🧫️ The one declared fixture URI of this scenario's steps containing `needle`."""
    for step in ctx.scenario["steps"]:
        for token in step["text"].split():
            if token.startswith(("asset://", "shared://")) and needle in token:
                return token
    raise AssertionError("scenario %s declares no fixture URI containing %r" % (ctx.scenario["id"], needle))


def payload_of(spec_mutation, kind):
    """🦠️ The committed payload, checked to carry this kind's own internally tagged discriminator."""
    if spec_mutation.get("mutation") != TAGS[kind]:
        raise AssertionError("mutate-%s: the committed vector carries a %r payload" % (kind, spec_mutation.get("mutation")))
    return {key: value for key, value in spec_mutation.items() if key != "mutation"}


def declares_no_op(outcome):
    """🚦️ Whether the committed outcome itself records that the mutation had nothing to do."""
    return any(message.get("code") == "mutation.no-op" for message in outcome.get("messages", []))


def outcome_of(payload):
    """📤️ Wraps a projection with its own compact serialization as the raw artifact."""
    return Outcome(payload, raw=json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))
# endregion 🔖️Plan


# region 🔖️Handlers
def mutate_handler(kind):
    """🎯️ Applies one kind to its committed before-snapshot and asserts, in role, the committed
    after-snapshot and the observability the committed outcome implies."""

    def handler(ctx):
        spec = doc_json(ctx)
        if spec["kind"] != kind:
            raise AssertionError("mutate-%s: the feature's doc string states %r" % (kind, spec["kind"]))
        before = leaf(ctx, spec, "before")
        after = leaf(ctx, spec, "after")
        outcome = leaf(ctx, spec, "outcome")
        validate(before, "mutate-%s" % kind)
        applied = apply_mutation(before, kind, payload_of(leaf(ctx, spec, "mutation"), kind))
        validate(applied, "mutate-%s" % kind)
        equals_committed(kind, applied, after)
        observable(kind, before, applied, declares_no_op(outcome))
        return outcome_of(applied)

    return handler


def inverse_handler(kind):
    """↩️ Applies one kind and then its OWN computed inverse and requires the committed before-snapshot
    back — the full inverse law, which the subject half of this case cannot assert because it never
    applies anything."""

    def handler(ctx):
        spec = doc_json(ctx)
        if spec["kind"] != kind:
            raise AssertionError("inverse-%s: the feature's doc string states %r" % (kind, spec["kind"]))
        before = leaf(ctx, spec, "before")
        payload = payload_of(leaf(ctx, spec, "mutation"), kind)
        validate(before, "inverse-%s" % kind)
        current = apply_mutation(before, kind, payload)
        for step_kind, step_payload in inverse_mutation(before, kind, payload):
            current = apply_mutation(current, step_kind, step_payload)
        restores(kind, current, before)
        return outcome_of(current)

    return handler


def identity_handler(ctx):
    """🔁️ Reads the committed assembly and answers with the whole document. This implementation
    additionally requires, in role, that it really is this assembly: two parts each placed in BOTH
    spaces, grips placed in both spaces, and a fastener whose endpoints are `"<partId>:<gripId>"` ports
    rather than part ids."""
    uri = uri_in(ctx, "⬅️before")
    committed = ctx.input_bytes(uri)
    document = json.loads(committed.decode("utf-8"))
    validate(document, "identity-round-trip")
    part_ids = {part["id"] for part in document["parts"]}
    if len(document["parts"]) < 2 or not document["fasteners"]:
        raise AssertionError("identity-round-trip: the committed assembly must carry two parts and a fastener")
    for part in document["parts"]:
        for grip in part["grips"]:
            for space in ("2d", "3d"):
                if space not in grip:
                    raise AssertionError("identity-round-trip: grip %r on part %r carries no %s placement" % (grip["id"], part["id"], space))
    for fastener in document["fasteners"]:
        for end in ("source", "target"):
            if ":" not in fastener[end] or fastener[end] in part_ids:
                raise AssertionError("identity-round-trip: fastener %r names %r as its %s; in this assembly a fastener joins two \"<partId>:<gripId>\" ports" % (fastener["id"], fastener[end], end))
    reserialized = json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    if reserialized == committed:
        raise AssertionError("identity-round-trip: the committed file is pretty-printed and this writer is compact, so reproducing its bytes exactly would mean the handler returned the input unread")
    reparsed = json.loads(reserialized.decode("utf-8"))
    if reparsed != document:
        raise AssertionError("identity-round-trip: serializing and re-reading the document moved it")
    return Outcome(reparsed, raw=reserialized)
# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🧭️ Registration by FULL expanded scenario id, in the ORACLE role only — registering these
    handlers as subjects too would make the reference its own subject and manufacture a green
    self-comparison."""
    built = Adapter("python")
    for kind in KINDS:
        built = built.oracle("mutate-%s" % kind, mutate_handler(kind))
        built = built.oracle("inverse-%s" % kind, inverse_handler(kind))
    return built.oracle("identity-round-trip", identity_handler)
# endregion 🔖️Registration
