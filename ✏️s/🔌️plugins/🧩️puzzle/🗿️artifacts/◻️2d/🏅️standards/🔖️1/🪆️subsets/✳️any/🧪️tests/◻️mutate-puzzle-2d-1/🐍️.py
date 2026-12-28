#!/usr/bin/env python3
"""🧩️ An INDEPENDENT second implementation of the `s.puzzle.2d` board document and its thirty-six
typed mutations, in Python, serving as this case's differential oracle.

**Why a second implementation and not a third-party library.** A `puzzle2d` document is a BOARD: nodes
carrying their own handles, edges that join two HANDLES rather than two nodes, and a metadata block
holding a manifest id, a kind-compatibility relation and an optional kind catalogue. No graph
interchange format models an edge whose endpoints are ports OWNED BY a node — GraphML, DOT and
GEXF all join node to node — and none of them reads `.dsl.semio`. What a reference genuinely can
adjudicate is this document's own algebra, and that the algebra IS adjudicable was settled in this
same wave by `mutate-fem2d-1` and `mutate-gismap-1`, which took Python second implementations over
this same carrier.

**What it was written from.**

* ``🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json`` — the five members of
  `Puzzle2dSnapshot`.
* the thirty-three committed payloads themselves, for the verbs and their argument lists. At the time
  this reference was written ``…/🧬️schema/🧬️mutations/🔣️.json`` could not supply them: despite its
  title `Puzzle2dMutation` it was a byte copy of the SNAPSHOT schema
  (`{schema, camera, nodes, edges, meta}`) and declared no mutation at all — the pre-migration
  whole-snapshot-shaped generic schema `s.architect.program`'s own mutation schema records itself as
  superseding, never replaced here. It has since been replaced: that file is now a real `oneOf` of the
  twenty-six branches, internally tagged on `mutation` with the camelCase variant name, and each
  ``🧬️mutations/<kind>/🧬️schema/🔣️.json`` leaf carries that same branch as its own per-mutation record.
  Both were written from the Rust types, and every payload this reference reads validates against
  them — so the argument lists below are now confirmed by a schema, not only by the payloads.
* rules 2, 4 and 7 of
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md` — the
  id-keyed collections, `connect`/`disconnect` for the edge collection and for the compatibility
  relation, and absolute `move`/`scale`.
* the thirty-three committed `(before, mutation, diff, outcome, after)` quintets, which are the only
  statement of four things: that a node's handle list is INSIDE the node rather than a register of its
  own, so removing a handle is a node mutation that CASCADES into the edges attached to it; that
  deleting a node severs every edge attached to any of ITS handles; that `replace-node-geometry`
  rebuilds shape and extent from its four arguments and drops every member whose argument is `null`;
  and that a member equal to its default is OMITTED from the carrier rather than written.
* the real-world vectors this ticket added on top of them, which decide three things the original
  twenty-six left open: `replace-node-handle` REPLACES the addressed handle (an unconnected tambour
  door of the shipped Nakagin tower, re-kinded, really moves the document);
  `replace-kind-catalogs` with a NULL argument is accepted and REMOVES the member; and a verb whose
  target the board does not hold REFUSES rather than doing nothing quietly.

**No Rust was read to write this.** `🦀️.rs` beside this file registers the SUBJECT half
only.

**Nothing is refused any more.** The two clauses this file used to argue — `replace-node-handle` and
`inverse-replace-kind-catalogs` — are both settled by committed vectors now; see `REFUSALS`.
"""

# region 🔖️Imports
import copy
import json
import math

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Vocabulary
MEMBERS = ("schema", "camera", "nodes", "edges", "meta")
"""🗂️ The five members `Puzzle2dSnapshot` declares — and the cross-language projection."""

OPTIONAL_MEMBERS = ("targetRegions",)
"""🎯️ The members a board carries only when it holds any. `targetRegions` is the flat analogue of
puzzle3d's `targetVolumes`: an empty collection is OMITTED, never written as `[]`, so a board that
never had a region and a board whose last one was deleted have the same wire form."""

REGION_MEMBERS = ("id", "x", "y", "width", "height", "hidden", "locked")
"""🎯️ The members every committed target region states. `label` is the one optional member, and
`hidden`/`locked` are ALWAYS written — unlike a node's, a region's flags carry no default-omission,
which the committed `create`/`delete` vectors state from both sides."""

DEFAULTS = {"visible": True, "locked": False, "root": False, "scale": 1.0}
"""🫥 The four members a committed snapshot OMITS when they hold their default. No committed document
states these values; the vectors state them indirectly and completely — each of the four appears in an
after-snapshot only when a verb sets it to the OTHER value, and the inverse scenario then requires the
member to disappear again, which pins the default from both sides."""

NODE_FIELDS = {"change-node-kind": ("nodeKind", "newNodeKind"), "edit-node-text": ("text", "newText"), "change-node-icon": ("iconKind", "newIconKind"), "change-node-anchor": ("anchor", "newAnchor"), "change-node-visible": ("visible", "newVisible"), "change-node-locked": ("locked", "newLocked"), "change-node-root": ("root", "newRoot"), "scale-node": ("scale", "newScale")}
"""✏️ The eight single-field node setters."""

EDGE_FIELDS = {"change-edge-kind": ("edgeKind", "newEdgeKind"), "change-edge-visible": ("visible", "newVisible"), "change-edge-locked": ("locked", "newLocked")}
"""🔗 The three single-field edge setters."""

REGION_FLAGS = {"change-target-region-hidden": ("hidden", "newHidden"), "change-target-region-locked": ("locked", "newLocked")}
"""🎯 The two single-flag target-region setters. They write their member unconditionally — a region
states `false` where a node omits it."""

REGION_GEOMETRY = {"move-target-region": (("x", "newX"), ("y", "newY")), "resize-target-region": (("width", "newWidth"), ("height", "newHeight"))}
"""🎯 The two whole-pair target-region geometry setters: an absolute FINAL-state corner, and an
absolute FINAL-state extent. Neither is a per-axis delta."""

NODE_GEOMETRY = (("shape", "newShape"), ("radius", "newRadius"), ("width", "newWidth"), ("height", "newHeight"))
"""🧊 `replace-node-geometry` rebuilds these four members in this order, dropping every one whose
argument is `null` — which is how its committed vector turns a circle with a radius into a rectangle
with a width and a height."""

EDGE_GEOMETRY = (("gap", "newGap"), ("shift", "newShift"), ("rise", "newRise"), ("rotation", "newRotation"), ("turn", "newTurn"), ("tilt", "newTilt"), ("x", "newX"), ("y", "newY"))
"""🧮 The eight geometry members of an edge. `replace-edge-geometry` names them with a `new` prefix;
`connect-handles` names them bare, which is the one place in this vocabulary where the same eight
values are addressed under two spellings."""

EDGE_TIPS = ("sourceTip", "targetTip")
"""🖇 The two optional edge tips, which `connect-handles` drops when its argument is `null`."""

COMPATIBILITY_FIELDS = ("source", "target", "bidirectional", "important", "specificity")
"""🤝 The members of one kind-compatibility record, in the order `connect-kind-compatibility` names
them."""

def compatibility_matches(rule, payload):
    """🤝 Match an owned rule by catalog and id, or an ambient rule by endpoints."""
    if payload.get("catalogId") is not None and payload.get("ruleId") is not None:
        return rule.get("catalogId") == payload["catalogId"] and rule.get("id") == payload["ruleId"]
    return rule.get("catalogId") is None and rule["source"] == payload["source"] and rule["target"] == payload["target"]


REFUSALS = {}
"""🚧️ Empty, and the emptiness is the finding. This file used to refuse `replace-node-handle`,
because its only vector supplied a genuinely different handle and yet declared `mutation.no-op` — a
reading equally consistent with an unimplemented verb, with a refusal of an edge-attached handle, and
with a refusal of a kind the `kindCompatibility` relation does not admit. It also refused
`inverse-replace-kind-catalogs`, because the only vector INSTALLED a catalogue and nothing said
whether the verb accepts a null argument. `🔌️rekinds` and
`🗑️clears` decide both: `replace-<singular>-<member>` replaces the
addressed record, exactly as `📓️derivation-rules.md` rule 2 states, and a null catalogue argument is
accepted and removes the member. The subject half agreed only after its diff builder was repaired —
its no-op guard ran BEFORE the replacement loop, so the verb could never move anything."""

KINDS = (
    "create-node",
    "delete-node",
    "move-node",
    "replace-node-geometry",
    "change-node-kind",
    "edit-node-text",
    "change-node-icon",
    "scale-node",
    "change-node-visible",
    "change-node-locked",
    "change-node-root",
    "change-node-anchor",
    "add-node-handle",
    "remove-node-handle",
    "replace-node-handle",
    "connect-handles",
    "disconnect-handles",
    "replace-edge-geometry",
    "change-edge-kind",
    "change-edge-tips",
    "change-edge-visible",
    "change-edge-locked",
    "change-manifest-id",
    "connect-kind-compatibility",
    "disconnect-kind-compatibility",
    "replace-kind-catalogs",
    "create-target-region",
    "delete-target-region",
    "move-target-region",
    "resize-target-region",
    "edit-target-region-label",
    "change-target-region-hidden",
    "change-target-region-locked",
    "drag-selection",
    "rotate-selection",
    "scale-selection",
)
"""🏷️ Every kind the catalog declares, in its declared order."""

SELECTION_KINDS = ("drag-selection", "rotate-selection", "scale-selection")
"""✋️ The three parametric selection transforms. Each names a TARGET SET rather than one record, and
its ids are classified by which collection holds them: a node id is a node, a target-region id a
region, anything else is absent; an empty or repeated target set breaks the schema and is refused as an
invariant before any of this. An absent id, a locked member and — for a rotation, because a target
region is an axis-aligned rectangle — a region are each skipped and reported as one
`mutation.partial` per reason; when nothing survives the vector refuses (`mutation.target-missing`);
identity parameters (a zero offset, a zero angle, a unit factor), or survivors that do not move, are a
`mutation.no-op`. Positions are read off the base, so the transform replays on any base."""


def tag_of(kind):
    """🔤️ The internally tagged `mutation` discriminator of a kind — lowerCamelCase of its words."""
    head, *rest = kind.split("-")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


TAGS = {kind: tag_of(kind) for kind in KINDS}

SPEC_VECTORS = (
    "create-node-alpha",
    "create-node-refused",
    "delete-node-alpha",
    "delete-node-refused",
    "move-node-alpha",
    "move-node-refused",
    "replace-node-geometry-alpha",
    "replace-node-geometry-refused",
    "change-node-kind-alpha",
    "change-node-kind-refused",
    "edit-node-text-alpha",
    "edit-node-text-refused",
    "change-node-icon-alpha",
    "change-node-icon-refused",
    "scale-node-alpha",
    "scale-node-refused",
    "change-node-visible-alpha",
    "change-node-visible-refused",
    "change-node-locked-alpha",
    "change-node-locked-refused",
    "change-node-root-alpha",
    "change-node-root-refused",
    "change-node-anchor-alpha",
    "change-node-anchor-refused",
    "add-node-handle-alpha",
    "add-node-handle-refused",
    "remove-node-handle-alpha",
    "remove-node-handle-refused",
    "replace-node-handle-refused",
    "connect-handles-alpha",
    "connect-handles-duplicate",
    "disconnect-handles-alpha",
    "disconnect-handles-refused",
    "replace-edge-geometry-alpha",
    "replace-edge-geometry-refused",
    "change-edge-kind-alpha",
    "change-edge-kind-refused",
    "change-edge-tips-alpha",
    "change-edge-tips-refused",
    "change-edge-visible-alpha",
    "change-edge-visible-refused",
    "change-edge-locked-alpha",
    "change-edge-locked-refused",
    "change-manifest-id-alpha",
    "connect-kind-compatibility-alpha",
    "disconnect-kind-compatibility-alpha",
    "disconnect-kind-compatibility-refused",
    "replace-kind-catalogs-alpha",
    "replace-kind-catalogs-cleared",
    "create-target-region-alpha",
    "create-target-region-refused",
    "delete-target-region-refused",
    "move-target-region-refused",
    "resize-target-region-refused",
    "edit-target-region-label-refused",
    "change-target-region-hidden-refused",
    "change-target-region-locked-refused",
    "drag-selection-mixed",
    "drag-selection-partial",
    "drag-selection-refused",
    "drag-selection-unchanged",
    "rotate-selection-mixed",
    "rotate-selection-partial",
    "rotate-selection-refused",
    "rotate-selection-unchanged",
    "scale-selection-mixed",
    "scale-selection-partial",
    "scale-selection-refused",
    "scale-selection-unchanged",
    "drag-selection-invariant",
    "rotate-selection-invariant",
    "scale-selection-invariant",
    "scale-selection-invariant-negative",
    "scale-node-invariant",
    "replace-node-geometry-invariant",
    "create-node-invariant",
    "add-node-handle-invariant",
    "replace-node-handle-invariant",
    "replace-kind-catalogs-invariant",
)
"""🧾️ The row ids of the case's third Examples table — every committed vector the two exhaustive
tables do not carry. A `mutate-<kind>` scenario id is a claim about that KIND, so a second row per
kind needs an identity of its own: `<kind>-alpha` is one of the synthetic two-node-board vectors kept
from before this corpus was rebuilt on the shipped examples, `<kind>-refused` a refusal committing the
contract-D6 `🔺️diff/🚫️.absent` sentinel, and `<kind>-duplicate`/`<kind>-cleared` the two
warning-level branches."""
# endregion 🔖️Vocabulary


# region 🔖️Document
def validate(document, where):
    """✅️ Holds the document to the shape the committed vectors agree on: five members, unique node,
    handle and edge ids, every edge attached to handles the board really holds, and no member left
    standing at its own default."""
    if not set(MEMBERS) <= set(document) or not set(document) <= set(MEMBERS) | set(OPTIONAL_MEMBERS):
        raise AssertionError("%s: a puzzle2d document must carry exactly %r plus at most %r, found %r" % (where, sorted(MEMBERS), sorted(OPTIONAL_MEMBERS), sorted(document)))
    if "targetRegions" in document:
        if not document["targetRegions"]:
            raise AssertionError("%s: an empty targetRegions collection is omitted, never written" % where)
        region_ids = []
        for region in document["targetRegions"]:
            region_ids.append(region["id"])
            if not set(REGION_MEMBERS) <= set(region) or not set(region) <= set(REGION_MEMBERS) | {"label"}:
                raise AssertionError("%s: target region %r must carry exactly %r plus at most a label, found %r" % (where, region["id"], sorted(REGION_MEMBERS), sorted(region)))
        if len(set(region_ids)) != len(region_ids):
            raise AssertionError("%s: targetRegions carries a duplicate id in %r" % (where, region_ids))
    if set(document["camera"]) != {"x", "y", "zoom"}:
        raise AssertionError("%s: camera must carry exactly x, y and zoom, found %r" % (where, sorted(document["camera"])))
    handles = {}
    node_ids = []
    for node in document["nodes"]:
        node_ids.append(node["id"])
        if node.get("shape") not in (None, "circle", "rectangle"):
            raise AssertionError("%s: a node declaring a shape must declare a circle or a rectangle, found %r on %r" % (where, node.get("shape"), node["id"]))
        for member, default in DEFAULTS.items():
            if member in node and node[member] == default:
                raise AssertionError("%s: node %r writes %s at its default %r, which a committed snapshot omits" % (where, node["id"], member, default))
        for handle in node["handles"]:
            if handle["id"] in handles:
                raise AssertionError("%s: handle %r is declared on two nodes" % (where, handle["id"]))
            handles[handle["id"]] = node["id"]
    if len(set(node_ids)) != len(node_ids):
        raise AssertionError("%s: nodes carries a duplicate id in %r" % (where, node_ids))
    edge_ids = []
    for edge in document["edges"]:
        edge_ids.append(edge["id"])
        for end in ("source", "target"):
            if edge[end] not in handles:
                raise AssertionError("%s: edge %r names %s handle %r, which no node on this board declares" % (where, edge["id"], end, edge[end]))
    if len(set(edge_ids)) != len(edge_ids):
        raise AssertionError("%s: edges carries a duplicate id in %r" % (where, edge_ids))
    if "manifestId" not in document["meta"] or "kindCompatibility" not in document["meta"]:
        raise AssertionError("%s: meta must carry a manifestId and a kindCompatibility relation, found %r" % (where, sorted(document["meta"])))


def node_at(document, identity, kind, where):
    """🔎️ The index of the node this kind addresses; an absent id is an error, never a no-op."""
    for at, node in enumerate(document["nodes"]):
        if node["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses node %r, which the before-snapshot does not hold" % (where, kind, identity))


def edge_at(document, identity, kind, where):
    """🔎️ The index of the edge this kind addresses."""
    for at, edge in enumerate(document["edges"]):
        if edge["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses edge %r, which the before-snapshot does not hold" % (where, kind, identity))


def region_at(document, identity, kind, where):
    """🔎️ The index of the target region this kind addresses; an absent id is an error, never a no-op."""
    for at, region in enumerate(document.get("targetRegions", [])):
        if region["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses target region %r, which the before-snapshot does not hold" % (where, kind, identity))


def written(record, member, value):
    """🫥 Writes a member, or REMOVES it when the value is the one a committed snapshot omits — a null
    argument and a value equal to the member's default are the two ways to say the same thing."""
    if value is None or (member in DEFAULTS and value == DEFAULTS[member]):
        record.pop(member, None)
    else:
        record[member] = value


FINITE_ARGUMENTS = {
    "move-node": ("newX", "newY"),
    "move-target-region": ("newX", "newY"),
    "resize-target-region": ("newWidth", "newHeight"),
    "connect-handles": ("gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y"),
    "replace-edge-geometry": ("newGap", "newShift", "newRise", "newRotation", "newTurn", "newTilt", "newX", "newY"),
    "drag-selection": ("dx", "dy"),
    "rotate-selection": ("pivotX", "pivotY", "angle"),
    "scale-selection": ("pivotX", "pivotY", "factor"),
}
"""🧱️ The arguments each kind's payload schema types as a plain JSON `number`: a finite value is the only
one a JSON number can carry, so anything else breaks the schema."""

POSITIVE_ARGUMENTS = {
    "scale-node": ("newScale",),
    "replace-node-geometry": ("newRadius", "newWidth", "newHeight"),
    "scale-selection": ("factor",),
}
"""🧱️ The arguments whose schema says `exclusiveMinimum: 0` (a null argument clears and is admitted)."""


def finite(value):
    """🔢️ A real JSON number, never a boolean, a NaN or an infinity."""
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def positive(value):
    """➕️ Absent, or a finite number greater than zero."""
    return value is None or (finite(value) and value > 0)


def handle_violation(handle):
    """🔘️ The first hard bound of the handle record a handle breaks, or `None`."""
    if not finite(handle["angle"]):
        return "handle angle is not finite"
    return next(("handle %s is not positive" % member for member in ("radius", "scale") if not positive(handle.get(member))), None)


def node_violation(node):
    """🔵️ The first hard bound of the node record a node breaks, or `None`."""
    if not (finite(node["x"]) and finite(node["y"])):
        return "node position is not finite"
    if node.get("shape") not in (None, "circle", "rectangle"):
        return "node shape %r is neither circle nor rectangle" % node.get("shape")
    if node.get("anchor") not in ("fixed", "derived"):
        return "node anchor %r is neither fixed nor derived" % node.get("anchor")
    member = next((member for member in ("radius", "width", "height", "scale") if not positive(node.get(member))), None)
    if member is not None:
        return "node %s is not positive" % member
    return next((violation for violation in map(handle_violation, node["handles"]) if violation), None)


def catalogs_violation(catalogs):
    """📚️ The first hard bound a kind catalogue breaks: a template angle, radius or rim parameter `t`, an
    author rank or a handle-kind order."""
    for kind in catalogs["nodes"]:
        for template in kind["handles"]:
            if not finite(template["angle"]) or not positive(template.get("radius")):
                return "template %r angle or radius is out of bounds" % template["id"]
            if template.get("t") is not None and not (finite(template["t"]) and 0 <= template["t"] <= 1):
                return "template %r rim parameter t %r lies off the outline" % (template["id"], template["t"])
        if any(author.get("rank") is not None and author["rank"] < 0 for author in kind["authors"]):
            return "an author rank is negative"
    if any(kind.get("order") is not None and kind["order"] < 0 for kind in catalogs["handles"]):
        return "a handle-kind order is negative"
    return None


def invariant_violation(kind, payload):
    """🧱️ Which hard bound of its own leaf schema this payload breaks, or `None` — the value both
    implementations must refuse as a Fatal `mutation.invariant` before they look at the board."""
    for argument in FINITE_ARGUMENTS.get(kind, ()):
        if not finite(payload[argument]):
            return "%s is not finite" % argument
    for argument in POSITIVE_ARGUMENTS.get(kind, ()):
        if not positive(payload.get(argument)):
            return "%s is not positive" % argument
    if kind == "replace-node-geometry" and payload.get("newShape") not in (None, "circle", "rectangle"):
        return "newShape %r is neither circle nor rectangle" % payload.get("newShape")
    if kind in ("create-node", "add-node-handle", "create-target-region") and payload.get("index") is not None and payload["index"] < 0:
        return "index is negative"
    if kind == "create-node":
        return node_violation(payload["node"])
    if kind == "add-node-handle":
        return handle_violation(payload["handle"])
    if kind == "replace-node-handle":
        return handle_violation(payload["newHandle"])
    if kind == "create-target-region":
        region = payload["targetRegion"]
        return next(("region %s is not finite" % member for member in ("x", "y", "width", "height") if not finite(region[member])), None)
    if kind == "replace-kind-catalogs" and payload["newCatalogs"] is not None:
        return catalogs_violation(payload["newCatalogs"])
    if kind == "connect-kind-compatibility" and payload["specificity"] not in ("general", "node", "edge", "handle", "wire", "vortex"):
        return "specificity %r is not a declared one" % payload["specificity"]
    if kind in SELECTION_KINDS:
        if not payload["targets"]:
            return "targets is empty"
        if len(set(payload["targets"])) != len(payload["targets"]):
            return "targets repeats an id"
    return None


def selection_transform(kind, payload):
    """✋️ The per-record rule of one selection kind — `(node rule, region rule or None, identity)`.
    A drag adds the offset; a rotation orbits the pivot counter-clockwise and turns every handle angle
    by the same amount; a scale spreads positions from the pivot (a node keeps its own size) and scales
    a region's corner AND extent."""
    if kind == "drag-selection":
        dx, dy = payload["dx"], payload["dy"]
        return (lambda node: dict(node, x=node["x"] + dx, y=node["y"] + dy)), (lambda region: dict(region, x=region["x"] + dx, y=region["y"] + dy)), dx == 0 and dy == 0
    cx, cy = payload["pivotX"], payload["pivotY"]
    if kind == "rotate-selection":
        radians = payload["angle"]
        sin, cos = math.sin(radians), math.cos(radians)

        def turned(node):
            moved = dict(node, x=cx + (node["x"] - cx) * cos - (node["y"] - cy) * sin, y=cy + (node["x"] - cx) * sin + (node["y"] - cy) * cos)
            moved["handles"] = [dict(handle, angle=handle["angle"] + radians) for handle in node["handles"]]
            return moved

        return turned, None, radians == 0
    factor = payload["factor"]
    return (lambda node: dict(node, x=cx + (node["x"] - cx) * factor, y=cy + (node["y"] - cy) * factor)), (lambda region: dict(region, x=cx + (region["x"] - cx) * factor, y=cy + (region["y"] - cy) * factor, width=region["width"] * factor, height=region["height"] * factor)), factor == 1


def select_and_transform(document, kind, payload):
    """🎯️ Applies one selection kind, answering the new document and the messages it raises; refuses
    (AssertionError) when no target survives."""
    node_rule, region_rule, identity = selection_transform(kind, payload)
    skipped = {"missing": [], "locked": [], "fixed": []}
    survivors = []
    regions = {region["id"]: region for region in document.get("targetRegions", [])}
    nodes = {node["id"]: node for node in document["nodes"]}
    for identity_of in payload["targets"]:
        if identity_of in nodes:
            (skipped["locked"] if nodes[identity_of].get("locked", False) else survivors).append(identity_of)
        elif identity_of in regions:
            reason = "locked" if regions[identity_of]["locked"] else ("fixed" if region_rule is None else None)
            (skipped[reason] if reason else survivors).append(identity_of)
        else:
            skipped["missing"].append(identity_of)
    if not survivors:
        raise AssertionError("mutate-%s: none of %r is an unlocked node or target region this transform applies to" % (kind, payload["targets"]))
    messages = [{"code": "mutation.partial", "level": "warning", "target": skipped[reason]} for reason in ("missing", "locked", "fixed") if skipped[reason]]
    moved = False
    if not identity:
        for at, node in enumerate(document["nodes"]):
            if node["id"] in survivors and node_rule(node) != node:
                document["nodes"][at] = node_rule(node)
                moved = True
        for at, region in enumerate(document.get("targetRegions", [])):
            if region_rule is not None and region["id"] in survivors and region_rule(region) != region:
                document["targetRegions"][at] = region_rule(region)
                moved = True
    if not moved:
        messages.append({"code": "mutation.no-op", "level": "warning", "target": list(payload["targets"])})
    return document, messages


def selection_messages_hold(kind, before, payload, outcome):
    """🗣️ A selection vector's committed messages are exactly the ones this implementation raises —
    code, level and the skipped ids in payload order."""
    if kind not in SELECTION_KINDS:
        return
    _document, messages = select_and_transform(copy.deepcopy(before), kind, payload)
    if messages != outcome.get("messages", []):
        raise AssertionError("mutate-%s: this implementation raises %s, the committed outcome declares %s" % (kind, json.dumps(messages), json.dumps(outcome.get("messages", []))))


def attached_to(document, handle_ids):
    """✂️ The edges attached to any of these handles, in board order — what a node or handle removal
    severs."""
    return [edge for edge in document["edges"] if edge["source"] in handle_ids or edge["target"] in handle_ids]
# endregion 🔖️Document


# region 🔖️Verbs
def apply_mutation(document, kind, payload):
    """🦠️ Applies one kind, answering the new document and the diagnostic codes it raised. A payload
    that breaks a hard bound of its own schema is refused first, whatever the board holds."""
    violation = invariant_violation(kind, payload)
    if violation is not None:
        raise AssertionError("mutate-%s: invariant: %s" % (kind, violation))
    document = copy.deepcopy(document)
    if kind == "create-node":
        if any(node["id"] == payload["node"]["id"] for node in document["nodes"]):
            raise AssertionError("mutate-%s: the board already holds node %r, and an id-keyed entity that exists cannot be re-created" % (kind, payload["node"]["id"]))
        index = payload.get("index")
        document["nodes"].insert(len(document["nodes"]) if index is None else index, copy.deepcopy(payload["node"]))
    elif kind == "delete-node":
        at = node_at(document, payload["id"], kind, "mutate")
        severed = {handle["id"] for handle in document["nodes"][at]["handles"]}
        document["nodes"].pop(at)
        document["edges"] = [edge for edge in document["edges"] if edge["source"] not in severed and edge["target"] not in severed]
    elif kind == "move-node":
        node = document["nodes"][node_at(document, payload["id"], kind, "mutate")]
        node["x"] = payload["newX"]
        node["y"] = payload["newY"]
    elif kind == "replace-node-geometry":
        node = document["nodes"][node_at(document, payload["id"], kind, "mutate")]
        for member, argument in NODE_GEOMETRY:
            node.pop(member, None)
            if payload.get(argument) is not None:
                node[member] = copy.deepcopy(payload[argument])
    elif kind in NODE_FIELDS:
        member, argument = NODE_FIELDS[kind]
        written(document["nodes"][node_at(document, payload["id"], kind, "mutate")], member, payload[argument])
    elif kind == "add-node-handle":
        node = document["nodes"][node_at(document, payload["nodeId"], kind, "mutate")]
        index = payload.get("index")
        node["handles"].insert(len(node["handles"]) if index is None else index, copy.deepcopy(payload["handle"]))
    elif kind == "remove-node-handle":
        node = document["nodes"][node_at(document, payload["nodeId"], kind, "mutate")]
        if not any(handle["id"] == payload["handleId"] for handle in node["handles"]):
            raise AssertionError("mutate-%s: node %r declares no handle %r" % (kind, payload["nodeId"], payload["handleId"]))
        node["handles"] = [handle for handle in node["handles"] if handle["id"] != payload["handleId"]]
        document["edges"] = [edge for edge in document["edges"] if edge["source"] != payload["handleId"] and edge["target"] != payload["handleId"]]
    elif kind == "replace-node-handle":
        node = document["nodes"][node_at(document, payload["nodeId"], kind, "mutate")]
        if not any(handle["id"] == payload["handleId"] for handle in node["handles"]):
            raise AssertionError("mutate-%s: node %r declares no handle %r" % (kind, payload["nodeId"], payload["handleId"]))
        node["handles"] = [copy.deepcopy(payload["newHandle"]) if handle["id"] == payload["handleId"] else handle for handle in node["handles"]]
    elif kind == "connect-handles":
        if any(edge["id"] == payload["id"] for edge in document["edges"]):
            return document
        edge = {"id": payload["id"], "source": payload["source"], "target": payload["target"]}
        written(edge, "edgeKind", payload["edgeKind"])
        for member, _argument in EDGE_GEOMETRY:
            edge[member] = payload[member]
        for tip in EDGE_TIPS:
            written(edge, tip, payload.get(tip))
        document["edges"].append(edge)
    elif kind == "disconnect-handles":
        document["edges"].pop(edge_at(document, payload["id"], kind, "mutate"))
    elif kind == "replace-edge-geometry":
        edge = document["edges"][edge_at(document, payload["id"], kind, "mutate")]
        for member, argument in EDGE_GEOMETRY:
            edge[member] = payload[argument]
    elif kind == "change-edge-tips":
        edge = document["edges"][edge_at(document, payload["id"], kind, "mutate")]
        for tip, argument in (("sourceTip", "newSourceTip"), ("targetTip", "newTargetTip")):
            if payload.get(argument) is None:
                edge.pop(tip, None)
            else:
                edge[tip] = payload[argument]
    elif kind in EDGE_FIELDS:
        member, argument = EDGE_FIELDS[kind]
        written(document["edges"][edge_at(document, payload["id"], kind, "mutate")], member, payload[argument])
    elif kind == "change-manifest-id":
        written(document["meta"], "manifestId", payload["newManifestId"])
    elif kind == "connect-kind-compatibility":
        document["meta"]["kindCompatibility"].append({member: payload[member] for member in (*COMPATIBILITY_FIELDS, "catalogId", "id") if payload.get(member) is not None})
    elif kind == "disconnect-kind-compatibility":
        held = [rule for rule in document["meta"]["kindCompatibility"] if compatibility_matches(rule, payload)]
        if not held:
            raise AssertionError("mutate-%s: the relation declares no %r to %r rule" % (kind, payload["source"], payload["target"]))
        document["meta"]["kindCompatibility"].remove(held[0])
    elif kind == "replace-kind-catalogs":
        written(document["meta"], "kindCatalogs", copy.deepcopy(payload["newCatalogs"]))
    elif kind == "create-target-region":
        if any(region["id"] == payload["targetRegion"]["id"] for region in document.get("targetRegions", [])):
            raise AssertionError("mutate-%s: the board already holds target region %r, and an id-keyed entity that exists cannot be re-created" % (kind, payload["targetRegion"]["id"]))
        held = document.setdefault("targetRegions", [])
        index = payload.get("index")
        held.insert(len(held) if index is None else index, copy.deepcopy(payload["targetRegion"]))
    elif kind == "delete-target-region":
        at = region_at(document, payload["id"], kind, "mutate")
        document["targetRegions"].pop(at)
        if not document["targetRegions"]:
            document.pop("targetRegions")
    elif kind in REGION_GEOMETRY:
        region = document["targetRegions"][region_at(document, payload["id"], kind, "mutate")]
        for member, argument in REGION_GEOMETRY[kind]:
            region[member] = payload[argument]
    elif kind in SELECTION_KINDS:
        document, _messages = select_and_transform(document, kind, payload)
    elif kind == "edit-target-region-label":
        region = document["targetRegions"][region_at(document, payload["id"], kind, "mutate")]
        if payload["newLabel"] is None:
            region.pop("label", None)
        else:
            region["label"] = payload["newLabel"]
    elif kind in REGION_FLAGS:
        member, argument = REGION_FLAGS[kind]
        document["targetRegions"][region_at(document, payload["id"], kind, "mutate")][member] = payload[argument]
    else:
        raise AssertionError("mutate-%s: this implementation declares no verb for that kind" % kind)
    return document


def inverse_mutation(document, kind, payload):
    """↩️ The kind's OWN inverse, expressed in this same closed vocabulary, computed against the
    pre-mutation document. `delete-node` and `remove-node-handle` invert to SEVERAL steps, because
    they sever edges: the node or handle is put back first and every severed edge is reconnected after
    it, in board order. A `create`/`add` inverts to a single removal, which is exact only for a
    TRAILING record unless the verb carries an index — both of these do."""
    if kind == "create-node":
        return [("delete-node", {"id": payload["node"]["id"]})]
    if kind == "delete-node":
        at = node_at(document, payload["id"], kind, "inverse")
        node = document["nodes"][at]
        severed = attached_to(document, {handle["id"] for handle in node["handles"]})
        steps = [("create-node", {"node": copy.deepcopy(node), "index": at})]
        return steps + [("connect-handles", reconnect(edge)) for edge in severed]
    if kind == "move-node":
        node = document["nodes"][node_at(document, payload["id"], kind, "inverse")]
        return [(kind, {"id": payload["id"], "newX": node["x"], "newY": node["y"]})]
    if kind == "replace-node-geometry":
        node = document["nodes"][node_at(document, payload["id"], kind, "inverse")]
        return [(kind, dict({"id": payload["id"]}, **{argument: copy.deepcopy(node[member]) if member in node else None for member, argument in NODE_GEOMETRY}))]
    if kind in NODE_FIELDS:
        member, argument = NODE_FIELDS[kind]
        node = document["nodes"][node_at(document, payload["id"], kind, "inverse")]
        return [(kind, {"id": payload["id"], argument: node.get(member, DEFAULTS.get(member))})]
    if kind == "add-node-handle":
        return [("remove-node-handle", {"nodeId": payload["nodeId"], "handleId": payload["handle"]["id"]})]
    if kind == "replace-node-handle":
        node = document["nodes"][node_at(document, payload["nodeId"], kind, "inverse")]
        held = next((handle for handle in node["handles"] if handle["id"] == payload["handleId"]), None)
        if held is None:
            raise AssertionError("inverse-%s: node %r declares no handle %r" % (kind, payload["nodeId"], payload["handleId"]))
        return [(kind, {"nodeId": payload["nodeId"], "handleId": payload["handleId"], "newHandle": copy.deepcopy(held)})]
    if kind == "remove-node-handle":
        node = document["nodes"][node_at(document, payload["nodeId"], kind, "inverse")]
        at = next(index for index, handle in enumerate(node["handles"]) if handle["id"] == payload["handleId"])
        severed = attached_to(document, {payload["handleId"]})
        steps = [("add-node-handle", {"nodeId": payload["nodeId"], "handle": copy.deepcopy(node["handles"][at]), "index": at})]
        return steps + [("connect-handles", reconnect(edge)) for edge in severed]
    if kind == "connect-handles":
        return [("disconnect-handles", {"id": payload["id"]})]
    if kind == "disconnect-handles":
        return [("connect-handles", reconnect(document["edges"][edge_at(document, payload["id"], kind, "inverse")]))]
    if kind == "replace-edge-geometry":
        edge = document["edges"][edge_at(document, payload["id"], kind, "inverse")]
        return [(kind, dict({"id": payload["id"]}, **{argument: edge[member] for member, argument in EDGE_GEOMETRY}))]
    if kind == "change-edge-tips":
        edge = document["edges"][edge_at(document, payload["id"], kind, "inverse")]
        return [(kind, {"id": payload["id"], "newSourceTip": edge.get("sourceTip"), "newTargetTip": edge.get("targetTip")})]
    if kind in EDGE_FIELDS:
        member, argument = EDGE_FIELDS[kind]
        edge = document["edges"][edge_at(document, payload["id"], kind, "inverse")]
        return [(kind, {"id": payload["id"], argument: edge.get(member, DEFAULTS.get(member))})]
    if kind == "change-manifest-id":
        return [(kind, {"newManifestId": document["meta"]["manifestId"]})]
    if kind == "connect-kind-compatibility":
        return [("disconnect-kind-compatibility", {"source": payload["source"], "target": payload["target"], **({"catalogId": payload["catalogId"], "ruleId": payload["id"]} if payload.get("catalogId") is not None and payload.get("id") is not None else {})})]
    if kind == "disconnect-kind-compatibility":
        held = next(rule for rule in document["meta"]["kindCompatibility"] if compatibility_matches(rule, payload))
        return [("connect-kind-compatibility", copy.deepcopy(held))]
    if kind == "replace-kind-catalogs":
        return [(kind, {"newCatalogs": copy.deepcopy(document["meta"].get("kindCatalogs"))})]
    if kind == "create-target-region":
        return [("delete-target-region", {"id": payload["targetRegion"]["id"]})]
    if kind == "delete-target-region":
        at = region_at(document, payload["id"], kind, "inverse")
        return [("create-target-region", {"targetRegion": copy.deepcopy(document["targetRegions"][at]), "index": at})]
    if kind in REGION_GEOMETRY:
        region = document["targetRegions"][region_at(document, payload["id"], kind, "inverse")]
        return [(kind, dict({"id": payload["id"]}, **{argument: region[member] for member, argument in REGION_GEOMETRY[kind]}))]
    if kind == "edit-target-region-label":
        region = document["targetRegions"][region_at(document, payload["id"], kind, "inverse")]
        return [(kind, {"id": payload["id"], "newLabel": region.get("label")})]
    if kind in REGION_FLAGS:
        member, argument = REGION_FLAGS[kind]
        region = document["targetRegions"][region_at(document, payload["id"], kind, "inverse")]
        return [(kind, {"id": payload["id"], argument: region[member]})]
    if kind in SELECTION_KINDS:
        moved, _messages = select_and_transform(copy.deepcopy(document), kind, payload)
        steps = []
        for node, after in zip(document["nodes"], moved["nodes"]):
            if (node["x"], node["y"]) != (after["x"], after["y"]):
                steps.append(("move-node", {"id": node["id"], "newX": node["x"], "newY": node["y"]}))
            steps += [("replace-node-handle", {"nodeId": node["id"], "handleId": handle["id"], "newHandle": copy.deepcopy(handle)}) for handle, turned in zip(node["handles"], after["handles"]) if handle != turned]
        for region, after in zip(document.get("targetRegions", []), moved.get("targetRegions", [])):
            if (region["x"], region["y"]) != (after["x"], after["y"]):
                steps.append(("move-target-region", {"id": region["id"], "newX": region["x"], "newY": region["y"]}))
            if (region["width"], region["height"]) != (after["width"], after["height"]):
                steps.append(("resize-target-region", {"id": region["id"], "newWidth": region["width"], "newHeight": region["height"]}))
        return steps
    raise AssertionError("inverse-%s: this implementation declares no inverse for that kind" % kind)


def reconnect(edge):
    """🔗 The `connect-handles` arguments that rebuild one edge exactly as it stands."""
    payload = {"id": edge["id"], "source": edge["source"], "target": edge["target"], "edgeKind": edge.get("edgeKind")}
    for member, _argument in EDGE_GEOMETRY:
        payload[member] = edge[member]
    for tip in EDGE_TIPS:
        payload[tip] = edge.get(tip)
    return payload
# endregion 🔖️Verbs


# region 🔖️Laws
def equals_committed(kind, produced, committed):
    """🎯️ The committed after-snapshot claim, member by member, with no tolerance and no ignored key.
    The optional collections are compared through `.get`, so a member one side omits and the other
    writes empty is a difference this law reports rather than skips."""
    for member in MEMBERS + OPTIONAL_MEMBERS:
        if produced.get(member) != committed.get(member):
            raise AssertionError("mutate-%s: %s is %s, the committed after-snapshot says %s" % (kind, member, json.dumps(produced.get(member), sort_keys=True)[:400], json.dumps(committed.get(member), sort_keys=True)[:400]))


def observable(kind, before, after, no_op):
    """👁️ A vector whose committed outcome does NOT declare `mutation.no-op` must move the compared
    projection; one that does must move nothing. The exemption is read off the committed outcome, not
    off a list this file keeps."""
    if no_op and before != after:
        raise AssertionError("mutate-%s: the committed outcome declares mutation.no-op, yet the document moved" % kind)
    if not no_op and before == after:
        raise AssertionError("mutate-%s: the committed vector declares this kind applied, yet the document did not move" % kind)


def restores(kind, restored, original):
    """↩️ The full inverse law: applying the kind and then its OWN computed inverse must land back on
    the committed before-snapshot, member for member and index for index."""
    for member in MEMBERS + OPTIONAL_MEMBERS:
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
        payload = payload_of(leaf(ctx, spec, "mutation"), kind)
        applied = apply_mutation(before, kind, payload)
        validate(applied, "mutate-%s" % kind)
        equals_committed(kind, applied, after)
        selection_messages_hold(kind, before, payload, outcome)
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
    """🔁️ Reads the committed board and answers with the whole document. This implementation
    additionally requires, in role, that it really is a board and not a graph: two nodes, at least
    three handles OWNED BY those nodes, and an edge whose two endpoints are handles rather than nodes."""
    uri = uri_in(ctx, "⬅️before")
    committed = ctx.input_bytes(uri)
    document = json.loads(committed.decode("utf-8"))
    validate(document, "identity-round-trip")
    handles = [handle["id"] for node in document["nodes"] for handle in node["handles"]]
    node_ids = {node["id"] for node in document["nodes"]}
    if len(document["nodes"]) < 2 or len(handles) < 3 or not document["edges"]:
        raise AssertionError("identity-round-trip: the committed board must carry two nodes, three handles and an edge, found %d/%d/%d" % (len(document["nodes"]), len(handles), len(document["edges"])))
    for edge in document["edges"]:
        for end in ("source", "target"):
            if edge[end] in node_ids:
                raise AssertionError("identity-round-trip: edge %r names the NODE %r as its %s; on this board an edge joins two handles" % (edge["id"], edge[end], end))
    reserialized = json.dumps(document, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    if reserialized == committed:
        raise AssertionError("identity-round-trip: the committed file is pretty-printed and this writer is compact, so reproducing its bytes exactly would mean the handler returned the input unread")
    reparsed = json.loads(reserialized.decode("utf-8"))
    if reparsed != document:
        raise AssertionError("identity-round-trip: serializing and re-reading the document moved it")
    return Outcome(reparsed, raw=reserialized)
def spec_vector_handler(ctx):
    """🧾️ The third table's vectors, whose verdict the row itself declares. `refused` requires this
    implementation to REFUSE — a verb whose target the board does not hold has no answer to give —
    and requires the committed bundle to carry the contract-D6 empty `🔺️diff/🚫️.absent` sentinel
    rather than an invented empty patch; `noop` requires it to accept and not move; `applied`
    requires the full forward and inverse laws, exactly as the exhaustive tables do."""
    spec = doc_json(ctx)
    kind = spec["kind"]
    if kind not in KINDS:
        raise AssertionError("spec-vector: the feature's doc string states %r, which is no declared kind" % kind)
    before = leaf(ctx, spec, "before")
    after = leaf(ctx, spec, "after")
    outcome = leaf(ctx, spec, "outcome")
    payload = payload_of(leaf(ctx, spec, "mutation"), kind)
    validate(before, "spec-vector-%s" % kind)
    if spec["verdict"] == "refused":
        if outcome.get("status") != "rejected" or not outcome.get("code"):
            raise AssertionError("spec-vector-%s: a refusal vector must declare a rejected status and a machine-readable code, found %r" % (kind, outcome))
        if not spec["diff"].endswith("🚫️.absent") or ctx.input_bytes(spec["diff"]):
            raise AssertionError("spec-vector-%s: contract D6 requires an EMPTY 🔺️diff/🚫️.absent sentinel beside a refusal, never an empty patch" % kind)
        try:
            apply_mutation(before, kind, payload)
        except AssertionError:
            equals_committed(kind, before, after)
            if (outcome["code"] == "mutation.invariant") != (invariant_violation(kind, payload) is not None):
                raise AssertionError("spec-vector-%s: the committed refusal is %r, this implementation's own invariant check says %r" % (kind, outcome["code"], invariant_violation(kind, payload)))
            if kind in SELECTION_KINDS and outcome.get("path") != payload["targets"]:
                raise AssertionError("spec-vector-%s: a refused selection names every target it was given, not %r" % (kind, outcome.get("path")))
            return outcome_of(after)
        raise AssertionError("spec-vector-%s: this implementation accepted a vector the committed outcome declares rejected" % kind)
    applied = apply_mutation(before, kind, payload)
    validate(applied, "spec-vector-%s" % kind)
    equals_committed(kind, applied, after)
    selection_messages_hold(kind, before, payload, outcome)
    observable(kind, before, applied, declares_no_op(outcome))
    if spec["verdict"] == "noop":
        return outcome_of(applied)
    current = applied
    for step_kind, step_payload in inverse_mutation(before, kind, payload):
        current = apply_mutation(current, step_kind, step_payload)
    restores(kind, current, before)
    return outcome_of(applied)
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
    for vector in SPEC_VECTORS:
        built = built.oracle("spec-vector-%s" % vector, spec_vector_handler)
    return built.oracle("identity-round-trip", identity_handler)
# endregion 🔖️Registration
