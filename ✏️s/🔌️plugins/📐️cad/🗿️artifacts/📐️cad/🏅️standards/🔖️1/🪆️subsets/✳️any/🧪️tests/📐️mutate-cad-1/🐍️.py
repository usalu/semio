#!/usr/bin/env python3
"""📐️ An INDEPENDENT second implementation of the `s.cad.cad` document and its twenty-one typed mutations,
in Python, serving as this case's differential oracle.

**Why a second implementation and not a third-party library.** A `cad` document holds no geometry at
all: it is a COMPOSITION — four fixed child slots (`shapeModel`, `buildingModel`, `energyModel`,
`structureClassicModel`), one child collection (`drawings`), a flat node tree, and reference lists
filed per model-definition id. Every one of those children is a HANDLE, `{childId, target}`, and the
target is written on the wire as a single string `"<artifactId>!<artifactKind>@<standard>/<subset>"`
that the snapshot carries expanded into a record. No CAD interchange format models a document whose
whole content is handles to other documents, and none of them reads `.dsl.semio`. That this algebra
IS adjudicable was settled in this same wave by `mutate-gismap-1`, which took a Python second
implementation over this same carrier.

**What it was written from.**

* ``🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json`` — the members of
  `CadSnapshot` and which of them are optional.
* rules 1, 2 and 7 of
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`.
* the committed `(before, mutation, diff, outcome, after)` quintets of all twenty-one kinds — applied, no-op and rejected — for the verbs and their
  argument lists and for the four things only they state: that a `create-<slot>-model` verb carries
  its child id EXPLICITLY rather than content-addressing it, so it can be reproduced; that it
  REHANDLES an occupied slot instead of refusing; that a `delete-<slot>-model` REMOVES the member from
  the document rather than nulling it; and that `replace-reference-media` rewrites five members of one
  reference and leaves its `origin`, `widthWorld`, `hidden` and `locked` alone.

**No Rust was read to write this.** `🦀️.rs` beside this file registers the SUBJECT half
only. All twenty-one kinds are adjudicated and none is refused: unlike `s.block.3d` or `s.architect.program`,
every child id in this vocabulary is supplied by the caller, so nothing here depends on a
content-addressing function no specification states.
"""

# region 🔖️Imports
import copy
import json

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Vocabulary
REQUIRED = ("schema", "id", "drawings", "breps", "referencesByModelDefinitionId", "nodes")
"""🗂️ The members every committed `CadSnapshot` carries."""

SLOTS = {"shape-model": "shapeModel", "building-model": "buildingModel", "energy-model": "energyModel", "structure-classic-model": "structureClassicModel"}
"""🧷 The four fixed child slots. Each is OPTIONAL: `delete-<slot>` removes the member outright, so a
document without it is well formed."""

LISTS = ("annotations", "constructionPlanes", "layers")
"""🗒️ The three members that are present only while they hold a row."""

MEMBERS = REQUIRED + LISTS + tuple(SLOTS.values())
"""🗂️ Every member that may appear — and the cross-language projection."""

REFERENCE_FIELDS = {"change-reference-hidden": ("hidden", "newHidden"), "change-reference-locked": ("locked", "newLocked"), "change-reference-width": ("widthWorld", "newWidthWorld"), "move-reference": ("origin", "newOrigin")}
"""🖼️ The four single-field reference setters, all addressed by `(modelDefinitionId, referenceId)`."""

MEDIA_FIELDS = (("sourceUrl", "newSourceUrl"), ("mediaKind", "newMediaKind"), ("orientation", "newOrientation"), ("scale", "newScale"), ("opacity", "newOpacity"))
"""🎞️ `replace-reference-media` rewrites exactly these five members of one reference and leaves its
placement and flags alone — which is what separates it from `replace-references`, the whole-list swap."""

KINDS = (
    "create-shape-model",
    "delete-shape-model",
    "create-building-model",
    "delete-building-model",
    "create-energy-model",
    "delete-energy-model",
    "create-structure-classic-model",
    "delete-structure-classic-model",
    "create-drawing",
    "delete-drawing",
    "create-brep",
    "delete-brep",
    "create-node",
    "delete-node",
    "rename-node",
    "change-reference-hidden",
    "change-reference-locked",
    "change-reference-width",
    "move-reference",
    "replace-reference-media",
    "replace-references",
    "create-annotation",
    "replace-annotation",
    "delete-annotation",
    "create-construction-plane",
    "delete-construction-plane",
    "create-layer",
    "delete-layer",
    "rename-layer",
    "reorder-layer",
    "change-layer-hidden",
    "change-layer-locked",
    "change-layer-color",
    "change-layer-material",
)
"""🏷️ Every kind the catalog declares, in its declared order."""


def tag_of(kind):
    """🔤️ The internally tagged `mutation` discriminator of a kind — lowerCamelCase of its words."""
    head, *rest = kind.split("-")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


TAGS = {kind: tag_of(kind) for kind in KINDS}

OUTCOMES = (
    ("create-shape-model", "no-op"),
    ("create-shape-model", "rejected"),
    ("delete-shape-model", "no-op"),
    ("create-building-model", "no-op"),
    ("create-building-model", "rejected"),
    ("delete-building-model", "no-op"),
    ("create-energy-model", "no-op"),
    ("create-energy-model", "rejected"),
    ("delete-energy-model", "no-op"),
    ("create-structure-classic-model", "no-op"),
    ("create-structure-classic-model", "rejected"),
    ("delete-structure-classic-model", "no-op"),
    ("create-drawing", "rejected"),
    ("delete-drawing", "rejected"),
    ("create-brep", "rejected"),
    ("delete-brep", "rejected"),
    ("create-node", "rejected"),
    ("delete-node", "rejected"),
    ("rename-node", "no-op"),
    ("rename-node", "rejected"),
    ("change-reference-hidden", "no-op"),
    ("change-reference-hidden", "rejected"),
    ("change-reference-locked", "no-op"),
    ("change-reference-locked", "rejected"),
    ("change-reference-width", "no-op"),
    ("change-reference-width", "rejected"),
    ("move-reference", "no-op"),
    ("move-reference", "rejected"),
    ("replace-reference-media", "no-op"),
    ("replace-reference-media", "rejected"),
    ("replace-references", "no-op"),
    ("create-annotation", "rejected"),
    ("replace-annotation", "rejected"),
    ("delete-annotation", "rejected"),
    ("create-construction-plane", "rejected"),
    ("delete-construction-plane", "rejected"),
    ("replace-annotation", "no-op"),
    ("create-layer", "rejected"),
    ("delete-layer", "rejected"),
    ("rename-layer", "no-op"),
    ("rename-layer", "rejected"),
    ("reorder-layer", "no-op"),
    ("reorder-layer", "rejected"),
    ("change-layer-hidden", "no-op"),
    ("change-layer-hidden", "rejected"),
    ("change-layer-locked", "no-op"),
    ("change-layer-locked", "rejected"),
    ("change-layer-color", "no-op"),
    ("change-layer-color", "rejected"),
    ("change-layer-material", "no-op"),
    ("change-layer-material", "rejected"),
)
"""🚦️ The kind and non-applied status of every committed no-op and rejected vector, in the feature's order."""

CHILD_DOMAINS = {"model": "model", "drawing": "drawing", "brep": "brep"}
"""🧷 The `subset` a child target of each handle family must name; any other domain is refused as an invariant violation."""


class Verdict(Exception):
    """🚦️ The non-applied answer of one mutation: `no-op` (nothing to do, the document stays) or `rejected` (a coded refusal at a path)."""

    def __init__(self, status, code=None, path=None):
        super().__init__("%s %s %s" % (status, code, path))
        self.status = status
        self.code = code
        self.path = path or []
# endregion 🔖️Vocabulary


# region 🔖️Document
def parse_target(target, where):
    """🎯️ Validates the owned reference without native URI interpretation."""
    if not isinstance(target, dict) or set(target) != {"artifactId", "dialect"} or not isinstance(target["dialect"], dict) or set(target["dialect"]) != {"artifactKind", "standard", "subset"}:
        raise AssertionError("%s: target must be an owned artifact reference" % where)
    if any(not isinstance(v, str) or not v for v in [target["artifactId"], *target["dialect"].values()]):
        raise AssertionError("%s: target identity is empty" % where)
    return copy.deepcopy(target)


def owned_by(target, domain):
    """🛂️ Whether a child target names the `s.stdio.semio` v1 `domain` dialect its handle family requires."""
    dialect = target["dialect"]
    return dialect["artifactKind"] == "s.stdio.semio" and dialect["standard"] == "v1" and dialect["subset"] == CHILD_DOMAINS[domain]


def print_target(handle):
    """🎯️ Retains the owned target in inverse mutation payloads."""
    return copy.deepcopy(handle["target"])


def validate(document, where):
    """✅️ Holds the document to the shape the committed vectors agree on: the six always-present
    members, only the four declared optional slots beyond them, well-formed child handles, unique node
    and drawing ids, and unique reference ids inside each model-definition list."""
    if not set(REQUIRED) <= set(document):
        raise AssertionError("%s: a cad document must carry %r, found %r" % (where, sorted(REQUIRED), sorted(document)))
    if not set(document) <= set(MEMBERS):
        raise AssertionError("%s: a cad document may carry only %r, found %r" % (where, sorted(MEMBERS), sorted(document)))
    for slot in SLOTS.values():
        if slot in document:
            check_handle(document[slot], where, slot)
    identifiers = []
    for handle in document["drawings"]:
        check_handle(handle, where, "drawings")
        identifiers.append(handle["childId"])
    if len(set(identifiers)) != len(identifiers):
        raise AssertionError("%s: drawings carries a duplicate childId in %r" % (where, identifiers))
    brep_ids = []
    for handle in document["breps"]:
        check_handle(handle, where, "breps")
        brep_ids.append(handle["childId"])
    if len(set(brep_ids)) != len(brep_ids):
        raise AssertionError("%s: breps carries a duplicate childId in %r" % (where, brep_ids))
    node_ids = [node["id"] for node in document["nodes"]]
    if len(set(node_ids)) != len(node_ids):
        raise AssertionError("%s: nodes carries a duplicate id in %r" % (where, node_ids))
    for definition, references in document["referencesByModelDefinitionId"].items():
        reference_ids = [reference["id"] for reference in references]
        if len(set(reference_ids)) != len(reference_ids):
            raise AssertionError("%s: the %r reference list carries a duplicate id in %r" % (where, definition, reference_ids))


def check_handle(handle, where, member):
    """🧷 One child handle: exactly a `childId` and an expanded `target`."""
    if set(handle) != {"childId", "target"}:
        raise AssertionError("%s: the %s child handle must carry exactly childId and target, found %r" % (where, member, sorted(handle)))
    if set(handle["target"]) != {"artifactId", "dialect"} or set(handle["target"]["dialect"]) != {"artifactKind", "standard", "subset"}:
        raise AssertionError("%s: the %s child handle's target is not an expanded dialect record" % (where, member))


def references_of(document, definition, kind, where):
    """🔎️ The reference list this kind addresses."""
    if definition not in document["referencesByModelDefinitionId"]:
        raise AssertionError("%s-%s: the committed vector addresses the %r reference list, which the before-snapshot does not hold" % (where, kind, definition))
    return document["referencesByModelDefinitionId"][definition]


def reference_at(references, identity, kind, where):
    """🔎️ The index of the reference this kind addresses."""
    for at, reference in enumerate(references):
        if reference["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses reference %r, which the before-snapshot does not hold" % (where, kind, identity))


def node_at(document, identity, kind, where):
    """🔎️ The index of the node this kind addresses."""
    for at, node in enumerate(document["nodes"]):
        if node["id"] == identity:
            return at
    raise AssertionError("%s-%s: the committed vector addresses node %r, which the before-snapshot does not hold" % (where, kind, identity))
# endregion 🔖️Document


# region 🔖️Verbs
def slot_of(kind):
    """🧷 The member a slot-lifecycle verb addresses, or `None`."""
    for noun, member in SLOTS.items():
        if kind in ("create-" + noun, "delete-" + noun):
            return member
    return None


def classify(document, kind, payload):
    """🦠️ Applies one kind and answers its outcome: the new document when it applied, or a raised
    `Verdict` when it was a no-op or a coded refusal. The input document is never modified."""
    document = copy.deepcopy(document)
    slot = slot_of(kind)
    if slot is not None:
        if kind.startswith("create-"):
            target = parse_target(payload["target"], "mutate-%s" % kind)
            if not owned_by(target, "model"):
                raise Verdict("rejected", "mutation.invariant", [payload["childId"]])
            handle = {"childId": payload["childId"], "target": target}
            if document.get(slot) == handle:
                raise Verdict("no-op")
            document[slot] = handle
        elif slot in document:
            document.pop(slot)
        else:
            raise Verdict("no-op")
    elif kind == "create-drawing":
        target = parse_target(payload["target"], "mutate-%s" % kind)
        if not owned_by(target, "drawing"):
            raise Verdict("rejected", "mutation.invariant", [payload["childId"]])
        if any(held["childId"] == payload["childId"] for held in document["drawings"]):
            raise Verdict("rejected", "mutation.duplicate-id", [payload["childId"]])
        document["drawings"].append({"childId": payload["childId"], "target": target})
    elif kind == "delete-drawing":
        at = next((index for index, handle in enumerate(document["drawings"]) if handle["childId"] == payload["childId"]), None)
        if at is None:
            raise Verdict("rejected", "mutation.target-missing", [payload["childId"]])
        document["drawings"].pop(at)
    elif kind == "create-brep":
        target = parse_target(payload["target"], "mutate-%s" % kind)
        if not owned_by(target, "brep") or payload["index"] > len(document["breps"]) or any(held["childId"] == payload["childId"] for held in document["breps"]):
            raise Verdict("rejected", "mutation.invariant", [payload["childId"]])
        document["breps"].insert(payload["index"], {"childId": payload["childId"], "target": target})
    elif kind == "delete-brep":
        at = next((index for index, handle in enumerate(document["breps"]) if handle["childId"] == payload["childId"]), None)
        if at is None:
            raise Verdict("rejected", "mutation.target-missing", [payload["childId"]])
        document["breps"].pop(at)
    elif kind == "create-node":
        if any(node["id"] == payload["node"]["id"] for node in document["nodes"]):
            raise Verdict("rejected", "mutation.duplicate-id", [payload["node"]["id"]])
        document["nodes"].append(copy.deepcopy(payload["node"]))
    elif kind == "delete-node":
        at = next((index for index, node in enumerate(document["nodes"]) if node["id"] == payload["nodeId"]), None)
        if at is None:
            raise Verdict("rejected", "mutation.target-missing", [payload["nodeId"]])
        document["nodes"].pop(at)
    elif kind == "rename-node":
        at = next((index for index, node in enumerate(document["nodes"]) if node["id"] == payload["nodeId"]), None)
        if at is None:
            raise Verdict("rejected", "mutation.target-missing", [payload["nodeId"]])
        if document["nodes"][at]["label"] == payload["newLabel"]:
            raise Verdict("no-op")
        document["nodes"][at]["label"] = payload["newLabel"]
    elif kind in REFERENCE_FIELDS or kind == "replace-reference-media":
        reference = addressed_reference(document, payload, kind)
        fields = [REFERENCE_FIELDS[kind]] if kind in REFERENCE_FIELDS else list(MEDIA_FIELDS)
        if all(reference[member] == payload[argument] for member, argument in fields):
            raise Verdict("no-op")
        for member, argument in fields:
            reference[member] = copy.deepcopy(payload[argument])
    elif kind.endswith(("-annotation", "-construction-plane")):
        document = classify_entry(document, kind, payload)
    elif kind in LAYER_KINDS:
        document = classify_layer(document, kind, payload)
    elif kind == "replace-references":
        references_of(document, payload["modelDefinitionId"], kind, "mutate")
        if document["referencesByModelDefinitionId"][payload["modelDefinitionId"]] == payload["references"]:
            raise Verdict("no-op")
        document["referencesByModelDefinitionId"][payload["modelDefinitionId"]] = copy.deepcopy(payload["references"])
    else:
        raise AssertionError("mutate-%s: this implementation declares no verb for that kind" % kind)
    return document


LAYER_FIELDS = {"rename-layer": ("name", "newName"), "change-layer-hidden": ("hidden", "newHidden"), "change-layer-locked": ("locked", "newLocked"), "change-layer-color": ("color", "newColor"), "change-layer-material": ("material", "newMaterial")}
"""🗂️ The five single-field layer setters; an unset colour or material is absent from the layer row."""

LAYER_KINDS = ("create-layer", "delete-layer", "reorder-layer", *LAYER_FIELDS)

MATERIALS = ("concrete", "steel", "timber", "brick", "glass", "aluminium", "insulation")


def canonical_color(text):
    """🎨️ Whether `text` is a lowercase `#rrggbb` colour."""
    return len(text) == 7 and text[0] == "#" and all(digit in "0123456789abcdef" for digit in text[1:])


def classify_layer(document, kind, payload):
    """🗂️ Applies one layer verb to the ordered layer list; a list without rows is absent."""
    rows = document.get("layers", [])
    identity = payload["layer"]["id"] if kind == "create-layer" else payload["layerId"]
    at = next((index for index, row in enumerate(rows) if row["id"] == identity), None)
    invariant = Verdict("rejected", "mutation.invariant", [identity])
    if kind == "create-layer":
        if at is not None:
            raise Verdict("rejected", "mutation.duplicate-id", [identity])
        row = payload["layer"]
        index = payload.get("index", len(rows))
        if index > len(rows) or ("color" in row and not canonical_color(row["color"])) or row.get("material", MATERIALS[0]) not in MATERIALS:
            raise invariant
        rows.insert(index, copy.deepcopy(row))
    elif at is None:
        raise Verdict("rejected", "mutation.target-missing", [identity])
    elif kind == "delete-layer":
        rows.pop(at)
    elif kind == "reorder-layer":
        if payload["newIndex"] >= len(rows):
            raise invariant
        if payload["newIndex"] == at:
            raise Verdict("no-op")
        rows.insert(payload["newIndex"], rows.pop(at))
    else:
        member, argument = LAYER_FIELDS[kind]
        value = payload.get(argument)
        if (member == "name" and not value.strip()) or (value is not None and ((member == "color" and not canonical_color(value)) or (member == "material" and value not in MATERIALS))):
            raise invariant
        if rows[at].get(member) == value:
            raise Verdict("no-op")
        rows[at].pop(member, None)
        if value is not None:
            rows[at][member] = value
    document.pop("layers", None)
    if rows:
        document["layers"] = rows
    return document


def inverse_layer(document, kind, payload):
    """↩️ The inverse of a layer verb against the pre-mutation document."""
    rows = document.get("layers", [])
    if kind == "create-layer":
        return [("delete-layer", {"layerId": payload["layer"]["id"]})]
    at = next(index for index, row in enumerate(rows) if row["id"] == payload["layerId"])
    if kind == "delete-layer":
        return [("create-layer", {"layer": copy.deepcopy(rows[at]), "index": at})]
    if kind == "reorder-layer":
        return [(kind, {"layerId": payload["layerId"], "newIndex": at})]
    member, argument = LAYER_FIELDS[kind]
    return [(kind, {"layerId": payload["layerId"], argument: rows[at].get(member)})]


ANCHORS = {"linear": 2, "aligned": 2, "angular": 3, "radial": 2, "note": 1}


def entry_of(kind):
    """🗒️ The list member, the payload row member and the payload id member of an annotation or plane kind."""
    return ("annotations", "annotation", "annotationId") if kind.endswith("-annotation") else ("constructionPlanes", "plane", "planeId")


def classify_entry(document, kind, payload):
    """🗒️ Creates, replaces or deletes one annotation or construction plane; a list without rows is absent."""
    member, row_member, id_member = entry_of(kind)
    rows = document.get(member, [])
    identity = payload[id_member] if kind.startswith("delete-") else payload[row_member]["id"]
    at = next((index for index, row in enumerate(rows) if row["id"] == identity), None)
    if kind.startswith("create-"):
        if at is not None:
            raise Verdict("rejected", "mutation.duplicate-id", [identity])
    elif at is None:
        raise Verdict("rejected", "mutation.target-missing", [identity])
    if not kind.startswith("delete-"):
        row = payload[row_member]
        if member == "annotations" and (ANCHORS.get(row["kind"]) != len(row["anchors"]) or (row["kind"] == "note" and not row["text"].strip())):
            raise Verdict("rejected", "mutation.invariant", [identity])
    if kind.startswith("create-"):
        rows.insert(payload.get("index", len(rows)), copy.deepcopy(payload[row_member]))
    elif kind.startswith("delete-"):
        rows.pop(at)
    elif rows[at] == payload[row_member]:
        raise Verdict("no-op")
    else:
        rows[at] = copy.deepcopy(payload[row_member])
    document.pop(member, None)
    if rows:
        document[member] = rows
    return document


def inverse_entry(document, kind, payload):
    """↩️ The inverse of an annotation or plane kind against the pre-mutation document."""
    member, row_member, id_member = entry_of(kind)
    rows = document.get(member, [])
    noun = kind.split("-", 1)[1]
    if kind.startswith("create-"):
        return [("delete-" + noun, {id_member: payload[row_member]["id"]})]
    identity = payload[id_member] if kind.startswith("delete-") else payload[row_member]["id"]
    at = next(index for index, row in enumerate(rows) if row["id"] == identity)
    if kind.startswith("delete-"):
        return [("create-" + noun, {row_member: copy.deepcopy(rows[at]), "index": at})]
    return [(kind, {row_member: copy.deepcopy(rows[at])})]


def addressed_reference(document, payload, kind):
    """🔎️ The reference a single-reference verb addresses, or a `target-missing` refusal at `[modelDefinitionId, referenceId]` when the list or the reference is absent."""
    references = document["referencesByModelDefinitionId"].get(payload["modelDefinitionId"])
    reference = next((held for held in references or [] if held["id"] == payload["referenceId"]), None)
    if reference is None:
        raise Verdict("rejected", "mutation.target-missing", [payload["modelDefinitionId"], payload["referenceId"]])
    return reference


def apply_mutation(document, kind, payload):
    """🦠️ Applies one kind that must APPLY: a no-op or a refusal is an error here, because every caller of
    this function holds a vector that declares `status: applied`."""
    try:
        return classify(document, kind, payload)
    except Verdict as verdict:
        raise AssertionError("mutate-%s: the committed vector declares this kind applied, yet it answered %s %s %s" % (kind, verdict.status, verdict.code or "", verdict.path)) from verdict


def inverse_mutation(document, kind, payload):
    """↩️ The kind's OWN inverse, expressed in this same closed vocabulary, computed against the
    pre-mutation document. A `create-<slot>` over an OCCUPIED slot inverts to another `create-<slot>`
    carrying the displaced handle, not to a `delete-` — which is only expressible because the child id
    is the caller's rather than a content address."""
    slot = slot_of(kind)
    if slot is not None:
        if kind.startswith("create-"):
            if slot not in document:
                return [("delete-" + kind[len("create-"):], {})]
            return [(kind, {"childId": document[slot]["childId"], "target": print_target(document[slot])})]
        if slot not in document:
            raise AssertionError("inverse-%s: the before-snapshot holds no %s slot to vacate" % (kind, slot))
        return [("create-" + kind[len("delete-"):], {"childId": document[slot]["childId"], "target": print_target(document[slot])})]
    if kind.endswith(("-annotation", "-construction-plane")):
        return inverse_entry(document, kind, payload)
    if kind in LAYER_KINDS:
        return inverse_layer(document, kind, payload)
    if kind == "create-drawing":
        return [("delete-drawing", {"childId": payload["childId"]})]
    if kind == "delete-drawing":
        handle = next(held for held in document["drawings"] if held["childId"] == payload["childId"])
        return [("create-drawing", {"childId": handle["childId"], "target": print_target(handle)})]
    if kind == "create-brep":
        return [("delete-brep", {"childId": payload["childId"]})]
    if kind == "delete-brep":
        at = next(index for index, held in enumerate(document["breps"]) if held["childId"] == payload["childId"])
        return [("create-brep", {"childId": payload["childId"], "target": print_target(document["breps"][at]), "index": at})]
    if kind == "create-node":
        return [("delete-node", {"nodeId": payload["node"]["id"]})]
    if kind == "delete-node":
        return [("create-node", {"node": copy.deepcopy(document["nodes"][node_at(document, payload["nodeId"], kind, "inverse")])})]
    if kind == "rename-node":
        return [(kind, {"nodeId": payload["nodeId"], "newLabel": document["nodes"][node_at(document, payload["nodeId"], kind, "inverse")]["label"]})]
    if kind in REFERENCE_FIELDS:
        member, argument = REFERENCE_FIELDS[kind]
        references = references_of(document, payload["modelDefinitionId"], kind, "inverse")
        held = references[reference_at(references, payload["referenceId"], kind, "inverse")]
        return [(kind, {"modelDefinitionId": payload["modelDefinitionId"], "referenceId": payload["referenceId"], argument: copy.deepcopy(held[member])})]
    if kind == "replace-reference-media":
        references = references_of(document, payload["modelDefinitionId"], kind, "inverse")
        held = references[reference_at(references, payload["referenceId"], kind, "inverse")]
        undo = {"modelDefinitionId": payload["modelDefinitionId"], "referenceId": payload["referenceId"]}
        undo.update({argument: copy.deepcopy(held[member]) for member, argument in MEDIA_FIELDS})
        return [(kind, undo)]
    if kind == "replace-references":
        return [(kind, {"modelDefinitionId": payload["modelDefinitionId"], "references": copy.deepcopy(references_of(document, payload["modelDefinitionId"], kind, "inverse"))})]
    raise AssertionError("inverse-%s: this implementation declares no inverse for that kind" % kind)
# endregion 🔖️Verbs


# region 🔖️Laws
def equals_committed(kind, produced, committed):
    """🎯️ The committed after-snapshot claim, member by member, with no tolerance and no ignored key."""
    for member in sorted(set(produced) | set(committed)):
        if produced.get(member, "⌀") != committed.get(member, "⌀"):
            raise AssertionError("mutate-%s: %s is %s, the committed after-snapshot says %s" % (kind, member, json.dumps(produced.get(member), sort_keys=True)[:400], json.dumps(committed.get(member), sort_keys=True)[:400]))


def observable(kind, before, after):
    """👁️ Every committed vector of this subset declares `status: applied`, so every one must move
    the compared projection. There is no exemption list here, and none is needed."""
    if before == after:
        raise AssertionError("mutate-%s: the committed vector declares this kind applied, yet the document did not move" % kind)


def restores(kind, restored, original):
    """↩️ The full inverse law: applying the kind and then its OWN computed inverse must land back on
    the committed before-snapshot, member for member and index for index."""
    for member in sorted(set(restored) | set(original)):
        if restored.get(member, "⌀") != original.get(member, "⌀"):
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


def outcome_of(payload):
    """📤️ Wraps a projection with its own compact serialization as the raw artifact."""
    return Outcome(payload, raw=json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))
# endregion 🔖️Plan


# region 🔖️Handlers
def mutate_handler(kind):
    """🎯️ Applies one kind to its committed before-snapshot and asserts, in role, the committed
    after-snapshot, the declared status and observability."""

    def handler(ctx):
        spec = doc_json(ctx)
        if spec["kind"] != kind:
            raise AssertionError("mutate-%s: the feature's doc string states %r" % (kind, spec["kind"]))
        before = leaf(ctx, spec, "before")
        after = leaf(ctx, spec, "after")
        outcome = leaf(ctx, spec, "outcome")
        if outcome.get("status") != "applied":
            raise AssertionError("mutate-%s: the committed outcome declares %r; this feature replays applied vectors only" % (kind, outcome.get("status")))
        validate(before, "mutate-%s" % kind)
        applied = apply_mutation(before, kind, payload_of(leaf(ctx, spec, "mutation"), kind))
        validate(applied, "mutate-%s" % kind)
        equals_committed(kind, applied, after)
        observable(kind, before, applied)
        return outcome_of(applied)

    return handler


def outcome_handler(kind, status):
    """🚦️ Replays one committed NO-OP or REJECTED vector: this implementation must answer the committed
    status — and for a refusal the committed code and path — and must leave the document exactly as
    committed, which is the before-snapshot itself."""

    def handler(ctx):
        spec = doc_json(ctx)
        if spec["kind"] != kind or spec["status"] != status:
            raise AssertionError("outcome-%s-%s: the feature's doc string states %r/%r" % (kind, status, spec["kind"], spec["status"]))
        before = leaf(ctx, spec, "before")
        after = leaf(ctx, spec, "after")
        outcome = leaf(ctx, spec, "outcome")
        if outcome.get("status") != status:
            raise AssertionError("outcome-%s-%s: the committed outcome declares %r" % (kind, status, outcome.get("status")))
        validate(before, "outcome-%s" % kind)
        try:
            classify(before, kind, payload_of(leaf(ctx, spec, "mutation"), kind))
        except Verdict as verdict:
            if verdict.status != status:
                raise AssertionError("outcome-%s-%s: this implementation answers %s" % (kind, status, verdict.status))
            if status == "rejected" and (verdict.code != outcome["code"] or verdict.path != outcome["path"]):
                raise AssertionError("outcome-%s-%s: this implementation refuses with %s at %r, the committed outcome says %s at %r" % (kind, status, verdict.code, verdict.path, outcome["code"], outcome["path"]))
        else:
            raise AssertionError("outcome-%s-%s: this implementation applies a mutation the committed vector declares %s" % (kind, status, status))
        equals_committed(kind, before, after)
        return outcome_of(before)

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
    """🔁️ Reads the committed document and answers with the whole of it. This implementation
    additionally requires, in role, that it really is the composition this case describes: all four
    fixed child slots occupied, a drawing child, a node tree and a reference list filed under the
    active model definition — and that every child target the snapshot carries expanded really does
    retain their exact fields through the owned mutation payload shape."""
    uri = uri_in(ctx, "⬅️before")
    committed = ctx.input_bytes(uri)
    document = json.loads(committed.decode("utf-8"))
    validate(document, "identity-round-trip")
    for slot in SLOTS.values():
        if slot not in document:
            raise AssertionError("identity-round-trip: the committed document must occupy the %s slot" % slot)
    if not document["drawings"] or not document["nodes"]:
        raise AssertionError("identity-round-trip: the committed document must carry a drawing child and a node tree")
    for member in list(SLOTS.values()) + ["drawings"]:
        for handle in ([document[member]] if member in SLOTS.values() else document[member]):
            if parse_target(print_target(handle), "identity-round-trip") != handle["target"]:
                raise AssertionError("identity-round-trip: the %s child target does not survive the owned reference payload" % member)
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
    for kind, status in OUTCOMES:
        built = built.oracle("outcome-%s-%s" % (kind, status), outcome_handler(kind, status))
    return built.oracle("identity-round-trip", identity_handler)
# endregion 🔖️Registration
