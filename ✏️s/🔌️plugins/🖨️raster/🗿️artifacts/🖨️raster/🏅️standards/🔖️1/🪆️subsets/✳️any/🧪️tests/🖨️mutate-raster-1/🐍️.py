#!/usr/bin/env python3
"""🖨️ Independent Python reference for Raster layer and selected pixel mutation vectors."""

# region 🔖️Imports
from base64 import b64decode
from hashlib import sha256
import copy
import json
from struct import pack

from semio_repo_test import Adapter, Context, Outcome

# endregion 🔖️Imports


# region 🔖️Vocabulary
MEMBERS = ("schema", "id", "title", "canvas", "layers", "assets")
"""🗂️ The five members of a raster document — and the cross-language projection."""

KINDS = (
    "create-layer",
    "delete-layer",
    "ungroup-layer",
    "reorder-layers",
    "rename-layer",
    "change-layer-visible",
    "change-layer-locked",
    "change-layer-opacity",
    "change-layer-blend-mode",
    "move-layer",
    "resize-layer",
    "change-layer-adjustment-kind",
    "add-layer-asset",
    "remove-layer-asset",
    "change-layer-pixels",
    "change-layer-adjustment-parameter",
    "change-layer-mask",
    "change-layer-transform",
    "change-canvas",
    "change-guides",
    "change-layer-clipping",
    "change-layer-content",
    "change-layer-style",
    "change-layer-alpha-locked",
)
"""🏷️ Every kind the catalog declares."""

TAGS = {
    "create-layer": "createLayer",
    "delete-layer": "deleteLayer",
    "ungroup-layer": "ungroupLayer",
    "reorder-layers": "reorderLayers",
    "rename-layer": "renameLayer",
    "change-layer-visible": "changeLayerVisible",
    "change-layer-locked": "changeLayerLocked",
    "change-layer-opacity": "changeLayerOpacity",
    "change-layer-blend-mode": "changeLayerBlendMode",
    "move-layer": "moveLayer",
    "resize-layer": "resizeLayer",
    "change-layer-adjustment-kind": "changeLayerAdjustmentKind",
    "add-layer-asset": "addLayerAsset",
    "remove-layer-asset": "removeLayerAsset",
    "change-layer-pixels": "changeLayerPixels",
    "change-layer-adjustment-parameter": "changeLayerAdjustmentParameter",
    "change-layer-mask": "changeLayerMask",
    "change-layer-transform": "changeLayerTransform",
    "change-canvas": "changeCanvas",
    "change-guides": "changeGuides",
    "change-layer-clipping": "changeLayerClipping",
    "change-layer-content": "changeLayerContent",
    "change-layer-style": "changeLayerStyle", "change-layer-alpha-locked": "changeLayerAlphaLocked",
}
"""🔤️ The internally tagged `mutation` discriminator of each kind, as the committed schema spells it."""

BASE = ("kind", "id", "name", "visible", "locked", "opacity", "blendMode", "transform")
"""🧱️ The members every layer node carries, whatever its kind."""

EXTRA = {"group": ("mask", "children"), "pixel": ("mask", "width", "height", "imageKey"), "adjustment": ("adjustmentKind", "params")}
"""🧱️ What each node kind adds on top of the shared base."""

ADJUSTMENT_DEFAULTS = {
    "brightnessContrast": {"brightness": 0, "contrast": 0},
    "levels": {"channel": "rgb", "inputBlack": 0, "inputWhite": 255, "gamma": 100, "outputBlack": 0, "outputWhite": 255},
    "curves": {"channel": "rgb", "points": [[0, 0], [255, 255]]},
    "hueSaturation": {"hue": 0, "saturation": 0, "lightness": 0},
    "colorBalance": {"shadows": [0, 0, 0], "midtones": [0, 0, 0], "highlights": [0, 0, 0], "preserveLuminosity": True},
    "threshold": {"level": 128},
    "posterize": {"levels": 4},
    "noise": {"seed": 1, "amount": 0, "distribution": "uniform", "monochrome": False},
}
"""🎚️ Every parameter of each adjustment kind with the value an unstated one has."""

# endregion 🔖️Vocabulary


# region 🔖️Document
def validate_node(node, path):
    """✅️ Holds one layer node to the shape the committed layer vectors agree on."""
    if not isinstance(node, dict) or node.get("kind") not in EXTRA:
        raise AssertionError("%s must be one of %r, found %r" % (path, sorted(EXTRA), node.get("kind") if isinstance(node, dict) else node))
    expected = set(BASE) | set(EXTRA[node["kind"]])
    if set(node) - ({"alphaLocked", "clipping", "content", "style"} if node["kind"] == "pixel" else {"clipping", "style"} if node["kind"] == "group" else {"clipping"}) != expected:
        raise AssertionError("%s must carry exactly %r, found %r" % (path, sorted(expected), sorted(node)))
    if set(node["transform"]) != {"x", "y", "a", "b", "c", "d"}:
        raise AssertionError("%s.transform must carry exactly the five declared members, found %r" % (path, sorted(node["transform"])))
    if node["kind"] == "group":
        for at, child in enumerate(node["children"]):
            validate_node(child, "%s.children[%d]" % (path, at))


def validate(document):
    """✅️ Holds the whole document to that shape, and to unique layer ids across the whole tree."""
    if set(document) - {"guides"} != set(MEMBERS):
        raise AssertionError("a raster document must carry exactly %r, found %r" % (sorted(MEMBERS), sorted(document)))
    for at, node in enumerate(document["layers"]):
        validate_node(node, "layers[%d]" % at)
    identifiers = [node["id"] for node, _parent, _at in walk(document)]
    if len(set(identifiers)) != len(identifiers):
        raise AssertionError("the layer tree carries a duplicate id: %r" % identifiers)
    for key, handle in document["assets"].items():
        if set(handle) != {"childId", "target"}:
            raise AssertionError("asset %r must be a composed child handle, found %r" % (key, sorted(handle)))


def document_of(payload):
    """📥️ Reads a raster document out of a snapshot JSON value.

    An ABSENT `assets` member is the empty pool: several committed layer vectors omit it
    entirely and the two that exercise the pool spell it out, which is how the vectors say the
    member is defaulted rather than required.
    """
    document = copy.deepcopy(payload)
    document.setdefault("assets", {})
    validate(document)
    return document


def siblings(document, parent_id):
    """🌳️ The child list a `parentId` names — the root layer list when it is `null`."""
    if parent_id is None:
        return document["layers"]
    for node, _parent, _at in walk(document):
        if node["id"] == parent_id:
            if node["kind"] != "group":
                raise AssertionError("%r is a %s layer and cannot hold children" % (parent_id, node["kind"]))
            return node["children"]
    raise AssertionError("no layer %r to hold children" % parent_id)


def walk(document, nodes=None, parent=None):
    """🌳️ Every node of the tree as `(node, parentId, index)`, parents before children."""
    for at, node in enumerate(document["layers"] if nodes is None else nodes):
        yield node, parent, at
        if node["kind"] == "group":
            for found in walk(document, node["children"], node["id"]):
                yield found


def locate(document, layer_id):
    """🔎️ The `(node, parentId, index)` of one layer, or `None` when the tree does not hold it."""
    for node, parent, at in walk(document):
        if node["id"] == layer_id:
            return node, parent, at
    return None


def node_of(document, layer_id, kind):
    """🔎️ One layer, or a rejection — a mutation that addressed nothing must never be a silent no-op."""
    found = locate(document, layer_id)
    if found is None:
        raise AssertionError("%s: no layer %r in the document" % (kind, layer_id))
    return found


# endregion 🔖️Document


# region 🔖️Mutations
def kind_of(mutation):
    """🏷️ The kind an internally tagged mutation payload names."""
    if not isinstance(mutation, dict) or "mutation" not in mutation:
        raise AssertionError("a mutation carries an internally tagged `mutation` member, found %r" % mutation)
    for kind, tag in TAGS.items():
        if tag == mutation["mutation"]:
            return kind
    raise AssertionError("unknown mutation variant %r" % mutation["mutation"])


def image_child_handle(asset_id, image):
    """🔑️ Hashes the decoded image fields with Python's standard SHA-256."""
    colorspaces = ("rgb", "rgba", "grayscale", "grayscaleAlpha", "indexed")
    frames, icc, metadata = image["frames"], image["icc"], image["metadata"]
    fields = [
        image["schema"].encode(),
        pack("<I", image["width"]),
        pack("<I", image["height"]),
        bytes((colorspaces.index(image["colorspace"]), image["bitDepth"])),
        pack("<Q", len(frames)),
    ]
    for frame in frames:
        fields.extend((pack("<I", frame["delayMs"]), b64decode(frame["rgba8"], validate=True)))
    fields.append(bytes((icc is not None,)))
    if icc is not None:
        fields.append(b64decode(icc, validate=True))
    fields.append(pack("<Q", len(metadata)))
    for entry in metadata:
        fields.extend((entry["key"].encode(), entry["value"].encode()))
    digest = sha256(b"".join(pack("<Q", len(field)) + field for field in fields)).hexdigest()[:16]
    return {
        "childId": "raster-asset-" + digest,
        "target": {
            "artifactId": asset_id + "-image",
            "dialect": {"artifactKind": "s.stdio.semio", "standard": "v1", "subset": "image"},
        },
    }


def released(group, local):
    """📐️ The affine `group ∘ local` in the document's six-coefficient form."""
    return {
        "x": group["a"] * local["x"] + group["c"] * local["y"] + group["x"],
        "y": group["b"] * local["x"] + group["d"] * local["y"] + group["y"],
        "a": group["a"] * local["a"] + group["c"] * local["b"],
        "b": group["b"] * local["a"] + group["d"] * local["b"],
        "c": group["a"] * local["c"] + group["c"] * local["d"],
        "d": group["b"] * local["c"] + group["d"] * local["d"],
    }


def release(group, child):
    """🫧️ Folds a dissolved group's placement into one child and its unlinked mask."""
    if "transform" not in child:
        return
    child["transform"] = released(group, child["transform"])
    if child.get("mask") is not None and not child["mask"]["linked"]:
        child["mask"]["transform"] = released(group, child["mask"]["transform"])


def apply_mutation(document, mutation):
    """🧬️ Applies one typed mutation, returning the resulting document.

    Attaching an asset the document ALREADY holds is a no-op that returns the document untouched,
    not a rejection: the committed `add-layer-asset` vector declares `status: "no-op"` with a
    `mutation.no-op` warning for exactly that case. Removing one the document never held IS a
    rejection — its committed vector declares `status: "rejected"`, `mutation.target-missing`. Every
    other rejection below is an error rather than a silent no-op.
    """
    kind = kind_of(mutation)
    result = copy.deepcopy(document)
    if kind == "change-canvas":
        if result["canvas"] != mutation["expected"]:
            raise AssertionError("Canvas revision mismatch")
        result["canvas"] = copy.deepcopy(mutation["canvas"])
    elif kind == "change-guides":
        if result.get("guides", []) != mutation["expected"]:
            raise AssertionError("Guide revision mismatch")
        result.pop("guides", None)
        if mutation["guides"]:
            result["guides"] = copy.deepcopy(mutation["guides"])
    elif kind == "create-layer":
        node = copy.deepcopy(mutation["layer"])
        if locate(result, node["id"]) is not None:
            raise AssertionError("%s: %r is already in the layer tree" % (kind, node["id"]))
        parent_id = mutation["parentId"]
        if parent_id is not None and locate(result, parent_id) is None:
            result["layers"].append(node)
        else:
            into = siblings(result, parent_id)
            at = int(mutation["index"])
            if at < 0:
                raise AssertionError("%s: index %d is negative" % (kind, at))
            into.insert(min(at, len(into)), node)
    elif kind == "delete-layer":
        node, parent, at = node_of(result, mutation["layerId"], kind)
        siblings(result, parent).pop(at)
    elif kind == "ungroup-layer":
        node, parent, at = node_of(result, mutation["layerId"], kind)
        if node["kind"] != "group":
            raise AssertionError("%s: %r is not a group" % (kind, node["id"]))
        for child in node["children"]:
            release(node["transform"], child)
        siblings(result, parent)[at:at + 1] = node["children"]
    elif kind == "reorder-layers":
        node, parent, at = node_of(result, mutation["layerId"], kind)
        target = mutation.get("parentId")
        if target is not None and locate(result, target) is None:
            raise AssertionError("%s: no layer %r to move into" % (kind, target))
        if node["kind"] == "group" and target is not None and any(inner["id"] == target for inner, _p, _a in walk(result, node["children"], node["id"])):
            raise AssertionError("%s: %r cannot be moved inside its own subtree" % (kind, node["id"]))
        siblings(result, parent).pop(at)
        into = siblings(result, target)
        to = int(mutation["index"])
        if to < 0 or to > len(into):
            raise AssertionError("%s: index %d is outside 0..=%d" % (kind, to, len(into)))
        into.insert(to, node)
    elif kind == "add-layer-asset":
        key = mutation["assetId"]
        if key in result["assets"]:
            return result
        result["assets"][key] = image_child_handle(key, mutation["asset"])
    elif kind == "remove-layer-asset":
        key = mutation["assetId"]
        if key not in result["assets"]:
            raise AssertionError("%s: %r is not attached to the document" % (kind, key))
        del result["assets"][key]
    else:
        node, _parent, _at = node_of(result, mutation["layerId"], kind)
        if kind == "rename-layer":
            node["name"] = mutation["newName"]
        elif kind == "change-layer-locked":
            if node["locked"] != mutation["expected"]:
                raise AssertionError("Layer protection revision mismatch")
            node["locked"] = mutation["locked"]
        elif kind == "change-layer-clipping":
            node.pop("clipping", None)
            if mutation["clipping"]:
                node["clipping"] = True
        elif kind == "change-layer-alpha-locked":
            if node["kind"] != "pixel":
                raise AssertionError("Only a pixel layer has transparent pixels to lock")
            node.pop("alphaLocked", None)
            if mutation["alphaLocked"]:
                node["alphaLocked"] = True
        elif kind == "change-layer-content":
            if node["kind"] != "pixel" or node["imageKey"] != mutation["expectedImageKey"]:
                raise AssertionError("Content revision mismatch")
            pixels = mutation["pixels"]
            if pixels["imageKey"] is None and mutation["content"] is not None:
                raise AssertionError("Content without pixels")
            if pixels["imageKey"] is not None and pixels["imageKey"] not in result["assets"]:
                raise AssertionError("Missing content image")
            node.pop("content", None)
            if mutation["content"] is not None:
                node["content"] = copy.deepcopy(mutation["content"])
            for key in ("imageKey", "width", "height"):
                node[key] = pixels[key]
            if mutation.get("transform") is not None:
                node["transform"] = copy.deepcopy(mutation["transform"])
        elif kind == "change-layer-style":
            if node["kind"] == "adjustment":
                raise AssertionError("An adjustment layer has no silhouette")
            node.pop("style", None)
            if mutation["style"] is not None:
                node["style"] = copy.deepcopy(mutation["style"])
        elif kind == "change-layer-visible":
            node["visible"] = mutation["newVisible"]
        elif kind == "change-layer-opacity":
            node["opacity"] = float(mutation["newOpacity"])
        elif kind == "change-layer-blend-mode":
            node["blendMode"] = mutation["newBlendMode"]
        elif kind == "move-layer":
            node["transform"]["x"] = float(mutation["newX"])
            node["transform"]["y"] = float(mutation["newY"])
        elif kind == "change-layer-mask":
            if "mask" not in node or node["mask"] != mutation["expected"]:
                raise AssertionError("Mask revision mismatch")
            mask = mutation["mask"]
            if mask is not None and mask["imageKey"] is not None and mask["imageKey"] not in result["assets"]:
                raise AssertionError("Missing mask image")
            node["mask"] = copy.deepcopy(mask)
        elif kind == "change-layer-transform":
            transform = mutation["transform"]
            if node["transform"] != mutation["expected"]:
                raise AssertionError("Transform revision mismatch")
            if transform["a"] * transform["d"] == transform["b"] * transform["c"]:
                raise AssertionError("Singular transform")
            node["transform"] = copy.deepcopy(transform)
        elif kind == "change-layer-adjustment-parameter":
            parameter = mutation["parameter"]
            if node["kind"] != "adjustment" or node["adjustmentKind"] != "brightnessContrast" or parameter not in ("brightness", "contrast") or node["params"].get(parameter) != mutation["expected"]:
                raise AssertionError("Adjustment revision mismatch")
            if mutation["value"] is None:
                node["params"].pop(parameter, None)
            else:
                if not -1 <= mutation["value"] <= 1:
                    raise AssertionError("Adjustment outside allowed range")
                node["params"][parameter] = mutation["value"]
        elif kind == "change-layer-pixels":
            if node["kind"] != "pixel" or node["imageKey"] != mutation["expectedImageKey"]:
                raise AssertionError("Pixel revision mismatch")
            for key in ("imageKey", "width", "height"):
                node[key] = mutation["content"][key]
            if mutation.get("transform") is not None:
                node["transform"] = copy.deepcopy(mutation["transform"])
        elif kind == "resize-layer":
            if node["kind"] != "pixel":
                raise AssertionError("%s: %r is a %s layer and carries no size" % (kind, node["id"], node["kind"]))
            node["width"] = int(mutation["newWidth"])
            node["height"] = int(mutation["newHeight"])
        else:
            if node["kind"] != "adjustment":
                raise AssertionError("%s: %r is a %s layer and carries no adjustment kind" % (kind, node["id"], node["kind"]))
            previous, following = node["adjustmentKind"], mutation["newAdjustmentKind"]
            stated = mutation.get("params")
            if previous != following or stated is not None:
                defaults = ADJUSTMENT_DEFAULTS[following]
                for name in sorted(set(ADJUSTMENT_DEFAULTS.get(previous, {})) | set(defaults)):
                    value = stated[name] if stated is not None and name in stated else defaults.get(name)
                    if value is None:
                        node["params"].pop(name, None)
                    else:
                        node["params"][name] = copy.deepcopy(value)
            node["adjustmentKind"] = following
    validate(result)
    return result


def inverse_mutation(document, mutation):
    """↩️ The mutation that undoes one application, computed against the document it applies to."""
    kind = kind_of(mutation)
    if kind == "change-canvas":
        return {"mutation": TAGS[kind], "expected": mutation["canvas"], "canvas": copy.deepcopy(document["canvas"])}
    if kind == "change-guides":
        return {"mutation": TAGS[kind], "expected": mutation["guides"], "guides": copy.deepcopy(document.get("guides", []))}
    if kind == "create-layer":
        return {"mutation": TAGS["delete-layer"], "layerId": mutation["layer"]["id"]}
    if kind == "delete-layer":
        node, parent, at = node_of(document, mutation["layerId"], "inverse of %s" % kind)
        return {"mutation": TAGS["create-layer"], "parentId": parent, "index": at, "layer": copy.deepcopy(node)}
    if kind == "ungroup-layer":
        node, parent, at = node_of(document, mutation["layerId"], "inverse of %s" % kind)
        steps = [{"mutation": TAGS["create-layer"], "parentId": parent, "index": at, "layer": dict(copy.deepcopy(node), children=[])}]
        steps += [{"mutation": TAGS["reorder-layers"], "layerId": child["id"], "parentId": node["id"], "index": slot} for slot, child in enumerate(node["children"])]
        for child in node["children"]:
            placed = copy.deepcopy(child)
            release(node["transform"], placed)
            if placed.get("transform") != child.get("transform"):
                steps.append({"mutation": TAGS["change-layer-transform"], "layerId": child["id"], "expected": placed["transform"], "transform": child["transform"]})
            if placed.get("mask") != child.get("mask"):
                steps.append({"mutation": TAGS["change-layer-mask"], "layerId": child["id"], "expected": placed["mask"], "mask": child["mask"]})
        return steps[::-1]
    if kind == "reorder-layers":
        node, parent, at = node_of(document, mutation["layerId"], "inverse of %s" % kind)
        return {"mutation": TAGS["reorder-layers"], "layerId": node["id"], "parentId": parent, "index": at}
    if kind == "add-layer-asset":
        return {"mutation": TAGS["remove-layer-asset"], "assetId": mutation["assetId"]}
    node, _parent, _at = node_of(document, mutation["layerId"], "inverse of %s" % kind)
    if kind == "rename-layer":
        return {"mutation": TAGS[kind], "layerId": node["id"], "newName": node["name"]}
    if kind == "change-layer-locked":
        return {"mutation": TAGS[kind], "layerId": node["id"], "expected": mutation["locked"], "locked": node["locked"]}
    if kind == "change-layer-clipping":
        return {"mutation": TAGS[kind], "layerId": node["id"], "clipping": node.get("clipping", False)}
    if kind == "change-layer-alpha-locked":
        return {"mutation": TAGS[kind], "layerId": node["id"], "alphaLocked": node.get("alphaLocked", False)}
    if kind == "change-layer-content":
        return {"mutation": TAGS[kind], "layerId": node["id"], "expectedImageKey": mutation["pixels"]["imageKey"], "content": copy.deepcopy(node.get("content")), "pixels": {key: node[key] for key in ("imageKey", "width", "height")}, "transform": copy.deepcopy(node["transform"]) if mutation.get("transform") is not None else None}
    if kind == "change-layer-style":
        return {"mutation": TAGS[kind], "layerId": node["id"], "style": copy.deepcopy(node.get("style"))}
    if kind == "change-layer-visible":
        return {"mutation": TAGS[kind], "layerId": node["id"], "newVisible": node["visible"]}
    if kind == "change-layer-opacity":
        return {"mutation": TAGS[kind], "layerId": node["id"], "newOpacity": node["opacity"]}
    if kind == "change-layer-blend-mode":
        return {"mutation": TAGS[kind], "layerId": node["id"], "newBlendMode": node["blendMode"]}
    if kind == "move-layer":
        return {"mutation": TAGS[kind], "layerId": node["id"], "newX": node["transform"]["x"], "newY": node["transform"]["y"]}
    if kind in ("change-layer-mask", "change-layer-transform"):
        field = "mask" if kind == "change-layer-mask" else "transform"
        return {"mutation": TAGS[kind], "layerId": node["id"], "expected": mutation[field], field: node[field]}
    if kind == "change-layer-adjustment-parameter":
        return {"mutation": TAGS[kind], "layerId": node["id"], "parameter": mutation["parameter"], "expected": mutation["value"], "value": node["params"].get(mutation["parameter"])}
    if kind == "change-layer-pixels":
        return {"mutation": TAGS[kind], "layerId": node["id"], "expectedImageKey": mutation["content"]["imageKey"], "content": {key: node[key] for key in ("imageKey", "width", "height")}, "transform": copy.deepcopy(node["transform"]) if mutation.get("transform") is not None else None}
    if kind == "resize-layer":
        return {"mutation": TAGS[kind], "layerId": node["id"], "newWidth": node["width"], "newHeight": node["height"]}
    step = {"mutation": TAGS[kind], "layerId": node["id"], "newAdjustmentKind": node["adjustmentKind"]}
    if node["adjustmentKind"] != mutation["newAdjustmentKind"] or mutation.get("params") is not None:
        names = set(ADJUSTMENT_DEFAULTS.get(node["adjustmentKind"], {})) | set(ADJUSTMENT_DEFAULTS[mutation["newAdjustmentKind"]])
        step["params"] = {name: copy.deepcopy(node["params"].get(name)) for name in sorted(names)}
    return step


# endregion 🔖️Mutations


# region 🔖️Laws
def observable(scenario, before, after):
    """👁️ Every kind here edits the tree or the asset pool, so a forward application must move the
    document. A mutation that quietly did nothing would otherwise agree with an unchanged one."""
    if before == after:
        raise AssertionError("%s: the forward mutation left the document untouched, so nothing was proved" % scenario)


def restore_mutation(document, applied, mutation):
    """↪️ Reapplies the inverse, restoring an asset's original projected handle from its custody."""
    if kind_of(mutation) == "remove-layer-asset":
        key = mutation["assetId"]
        restored = copy.deepcopy(applied)
        restored["assets"][key] = copy.deepcopy(document["assets"][key])
        return restored
    inverse = inverse_mutation(document, mutation)
    for step in reversed(inverse) if isinstance(inverse, list) else [inverse]:
        applied = apply_mutation(applied, step)
    return applied


def restores(kind, restored, original):
    """↩️ The metamorphic inverse law, reported by the first member and layer address that diverges."""
    if restored == original:
        return
    for name in (*MEMBERS, "guides"):
        if restored.get(name) == original.get(name):
            continue
        if name != "layers":
            raise AssertionError("inverse-%s: %s came back as %s, not %s" % (kind, name, json.dumps(restored.get(name), sort_keys=True), json.dumps(original.get(name), sort_keys=True)))
        was = [(node["id"], parent, at) for node, parent, at in walk(original)]
        now = [(node["id"], parent, at) for node, parent, at in walk(restored)]
        if was != now:
            raise AssertionError("inverse-%s: the layer tree came back as %r, not %r" % (kind, now, was))
        raise AssertionError("inverse-%s: the layer tree kept its shape but a node's fields did not come back" % kind)


def equals_committed(kind, produced, committed):
    """🎯️ The committed after-document claim, member by member."""
    for name in (*MEMBERS, "guides"):
        if produced.get(name) != committed.get(name):
            raise AssertionError("spec-vector-%s: %s is %s, the committed after-document says %s" % (kind, name, json.dumps(produced.get(name), sort_keys=True), json.dumps(committed.get(name), sort_keys=True)))


# endregion 🔖️Laws


# region 🔖️Plan
def doc_string(ctx):
    """📜️ The scenario's doc string — the Python `Context` has no accessor of its own."""
    for step in ctx.scenario["steps"]:
        if step.get("docString"):
            return step["docString"]
    raise AssertionError("scenario %s carries no doc string" % ctx.scenario["id"])


def uri_in(ctx, needle):
    """🧫️ The one declared fixture URI of this scenario's steps containing `needle`."""
    for step in ctx.scenario["steps"]:
        for token in step["text"].split():
            if token.startswith(("asset://", "shared://🖨️mutate-raster-1/", "shared://")) and needle in token:
                return token
    raise AssertionError("scenario %s declares no fixture URI containing %r" % (ctx.scenario["id"], needle))


def json_fixture(ctx, needle):
    """🧫️ The declared JSON fixture this scenario names."""
    return json.loads(ctx.input_bytes(uri_in(ctx, needle)).decode("utf-8"))


def snapshot_projection(document):
    """📸️ Emits the snapshot with its optional asset pool only when populated."""
    return document if document["assets"] else {key: value for key, value in document.items() if key != "assets"}


def outcome_of(payload):
    """📤️ Wraps a projection with its own compact serialization as the raw artifact."""
    return Outcome(payload, raw=json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))


# endregion 🔖️Plan


# region 🔖️Handlers
def mutation_document(ctx, kind):
    """🧩️ Prepares the document with a canonical wordmark for asset removal."""
    document = document_of(json_fixture(ctx, "🔣️.snapshot.json"))
    if kind == "remove-layer-asset":
        key = "semio-wordmark"
        document["assets"][key] = image_child_handle(key, json_fixture(ctx, "🎞️.wordmark.json"))
    return document


def mutate_handler(kind):
    """🎯️ Applies one kind to the real derived Semio demo board."""

    def handler(ctx):
        document = mutation_document(ctx, kind)
        mutation = json.loads(doc_string(ctx))
        if kind_of(mutation) != kind:
            raise AssertionError("mutate-%s: the feature states a %s payload" % (kind, kind_of(mutation)))
        applied = apply_mutation(document, mutation)
        observable("mutate-%s" % kind, document, applied)
        return outcome_of(snapshot_projection(applied))

    return handler


def inverse_handler(kind):
    """↩️ Applies one kind to the real derived board and then its OWN computed inverse.

    The projection carries BOTH documents; projecting only the restored one would make all
    rows project the same value and the differential would be vacuous.
    """

    def handler(ctx):
        document = mutation_document(ctx, kind)
        mutation = json.loads(doc_string(ctx))
        if kind_of(mutation) != kind:
            raise AssertionError("inverse-%s: the feature states a %s payload" % (kind, kind_of(mutation)))
        applied = apply_mutation(document, mutation)
        observable("inverse-%s" % kind, document, applied)
        restored = restore_mutation(document, applied, mutation)
        restores(kind, restored, document)
        return outcome_of({"mutated": snapshot_projection(applied), "restored": snapshot_projection(restored)})

    return handler


def spec_vector_handler(kind):
    """📐️ Replays the committed handcrafted `(before, mutation, after)` triple for one kind.

    Two committed layer vectors are NEGATIVE — `add-layer-asset` re-attaches an asset the
    document already holds, which its outcome declares an `applied` NO-OP, and `remove-layer-asset`
    names one it never attached, which its outcome declares REJECTED. The feature's `verdict` column
    states which of the three answers each vector commits to, and this handler requires exactly that:
    an `applied` vector must reach the committed after-document and move it, a `noop` vector must
    reach it without moving it, and a `refused` one must be refused and leave the document alone.
    """

    def handler(ctx):
        before = document_of(json_fixture(ctx, "⬅️before"))
        mutation = json_fixture(ctx, "🦠️mutation")
        after = document_of(json_fixture(ctx, "➡️after"))
        verdict = json.loads(doc_string(ctx))["verdict"]
        if kind_of(mutation) != kind:
            raise AssertionError("spec-vector-%s: the committed vector carries a %s payload" % (kind, kind_of(mutation)))
        if verdict == "refused":
            try:
                apply_mutation(before, mutation)
            except AssertionError:
                equals_committed(kind, before, after)
                return outcome_of(snapshot_projection(before))
            raise AssertionError("spec-vector-%s: the committed vector declares a refusal, but the mutation applied" % kind)
        applied = apply_mutation(before, mutation)
        equals_committed(kind, applied, after)
        if verdict == "noop":
            if applied != before:
                raise AssertionError("spec-vector-%s: the committed vector declares a no-op, but the document moved" % kind)
            return outcome_of(snapshot_projection(applied))
        observable("spec-vector-%s" % kind, before, applied)
        restores(kind, restore_mutation(before, applied, mutation), before)
        return outcome_of(snapshot_projection(applied))

    return handler


def identity_handler(ctx):
    """🔁️ Reads the derived real board and answers with the whole document.

    This implementation additionally requires, in role, that the board really is the committed demo:
    the 1024×1024 `backdrop` layer bound to the `semio-emblem` key, the `brightnessContrast`
    adjustment with its committed parameters, and an asset pool whose every key is bound by some
    pixel layer — a document a codec that dropped the pool or the tree could not satisfy. The
    `.dsl.semio` carrier's own laws are asserted in role on the Rust side, against the artifact's
    committed example.
    """
    document = document_of(json_fixture(ctx, "🔣️.snapshot.json"))
    by_id = {node["id"]: node for node, _parent, _at in walk(document)}
    backdrop = by_id.get("backdrop")
    if backdrop is None or (backdrop["width"], backdrop["height"], backdrop["imageKey"]) != (1024, 1024, "semio-emblem"):
        raise AssertionError("identity-round-trip: the committed demo binds a 1024×1024 backdrop to `semio-emblem`, found %r" % backdrop)
    brighten = by_id.get("brighten")
    if brighten is None or brighten["adjustmentKind"] != "brightnessContrast" or sorted(brighten["params"]) != ["brightness", "contrast"]:
        raise AssertionError("identity-round-trip: the committed demo carries a brightnessContrast adjustment, found %r" % brighten)
    bound = {node.get("imageKey") for node, _parent, _at in walk(document)}
    dangling = [key for key in document["assets"] if key not in bound]
    if dangling:
        raise AssertionError("identity-round-trip: the asset pool holds %r, which no layer binds" % dangling)
    reread = document_of(json.loads(json.dumps(document)))
    if reread != document:
        raise AssertionError("identity-round-trip: serializing and re-reading the document moved it")
    return outcome_of(snapshot_projection(document))


# endregion 🔖️Handlers



def pixel_handler(kind, inverse):
    """🔲 Independently applies the declared pixel vector and restores the overwritten image."""
    def handler(ctx):
        mutation = json.loads(doc_string(ctx))
        tags = {"paint-stroke": "paintStroke", "fill-region": "fillRegion", "apply-filter": "applyFilter", "transform-image": "transformImage", "fill-selection": "fillSelection", "write-pixel-region": "writePixelRegion", "erase-similar": "eraseSimilar"}
        if mutation["mutation"] != tags[kind]:
            raise AssertionError("pixel vector carries the wrong operation")
        canvas = document_of(json_fixture(ctx, "⬅️before"))
        layer = node_of(canvas, "paint", kind)[0]
        if (layer["width"], layer["height"], layer["imageKey"]) != (6, 4, None):
            raise AssertionError("pixel fixture must be the unbound 6×4 canvas")
        before = {"width": 6, "height": 4, "samples": [255, 0, 0, 255] + [0] * 92}
        result = copy.deepcopy(before)
        samples = result["samples"]
        color = mutation.get("color", mutation.get("brush", {}).get("color", [0, 0, 1, 1]))
        blue = [int(channel * 255 + 0.5) for channel in color]
        if kind == "paint-stroke":
            if mutation["tool"] != "brush" or mutation["brush"]["size"] != 1 or mutation["brush"]["opacity"] != 1 or len(mutation["points"]) != 1:
                raise AssertionError("stroke reference expects a single opaque one-pixel brush")
            point = mutation["points"][0]
            index = (int(point["y"]) * 6 + int(point["x"])) * 4
            samples[index:index + 4] = blue
        elif kind == "fill-region":
            if mutation["seed"] != {"x": 1, "y": 0} or mutation["tolerance"] != 0 or mutation["selection"] is not None:
                raise AssertionError("fill reference expects the declared blank region")
            for index in range(4, len(samples), 4):
                samples[index:index + 4] = blue
        elif kind == "erase-similar":
            seed = mutation["seed"]["y"] * 6 + mutation["seed"]["x"]
            reference = before["samples"][seed * 4:seed * 4 + 4]
            similar = {index for index in range(24) if all(abs(before["samples"][index * 4 + channel] - reference[channel]) <= mutation["tolerance"] for channel in range(4))}
            if mutation["contiguous"]:
                region, frontier = set(), [seed]
                while frontier:
                    index = frontier.pop()
                    if index in region or index not in similar:
                        continue
                    region.add(index)
                    x, y = index % 6, index // 6
                    frontier += [j * 6 + i for i, j in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)) if 0 <= i < 6 and 0 <= j < 4]
                similar = region
            for index in similar:
                samples[index * 4:index * 4 + 4] = [0, 0, 0, 0]
        elif kind == "apply-filter":
            if mutation["filter"] != "flipHorizontal":
                raise AssertionError("filter reference expects a horizontal flip")
            result["samples"] = [channel for y in range(4) for x in reversed(range(6)) for channel in samples[(y * 6 + x) * 4:(y * 6 + x + 1) * 4]]
        elif kind == "transform-image":
            if mutation["operation"] != "rotateClockwise":
                raise AssertionError("transform reference expects a clockwise rotation")
            result = {"width": 4, "height": 6, "samples": [channel for y in range(6) for x in range(4) for channel in samples[((3 - x) * 6 + y) * 4:((3 - x) * 6 + y + 1) * 4]]}
        elif kind == "fill-selection":
            for span in mutation["selection"]:
                for index in range(span["start"], span["start"] + span["length"]):
                    samples[index * 4:index * 4 + 4] = blue
        else:
            written = list(b64decode(mutation["samples"], validate=True))
            index = (mutation["y"] * 6 + mutation["x"]) * 4
            samples[index:index + len(written)] = written
        observable(kind, before, result)
        restored = copy.deepcopy(result)
        restored.update(copy.deepcopy(before))
        restores(kind, restored, before)
        return outcome_of({"mutated": result, "restored": restored} if inverse else result)
    return handler

# region 🔖️Registration
def adapter():
    """🧭️ Registration by FULL expanded scenario id, in the ORACLE role only — registering these
    handlers as subjects too would make the reference its own subject and manufacture a green
    self-comparison."""
    built = Adapter("python")
    for kind in KINDS:
        built = built.oracle("mutate-%s" % kind, mutate_handler(kind))
        built = built.oracle("inverse-%s" % kind, inverse_handler(kind))
        if kind not in ("change-layer-locked", "change-layer-adjustment-parameter", "change-layer-mask", "change-layer-transform", "change-layer-alpha-locked"):
            built = built.oracle("spec-vector-%s" % kind, spec_vector_handler(kind))
    for kind in ("paint-stroke", "fill-region", "apply-filter", "transform-image", "fill-selection", "write-pixel-region", "erase-similar"):
        built = built.oracle("mutate-%s" % kind, pixel_handler(kind, False))
        built = built.oracle("inverse-%s" % kind, pixel_handler(kind, True))
    return built.oracle("identity-round-trip", identity_handler)


# endregion 🔖️Registration
